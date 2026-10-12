//! Imports a folder of Markdown records with YAML front matter into `itil` (REQ-001 §3).
//!
//! The importer knows the tool only through its command line: it runs `itil --json` and reads the answers, so it
//! builds and is tested without the tool's crates (TSK-023).

mod document;
mod import;
mod itil;
mod mapping;
mod plan;
mod report;
mod values;
mod workflow;

use std::path::PathBuf;
use std::process::ExitCode;

use clap::Parser;

use crate::itil::Itil;
use crate::mapping::Mapping;
use crate::report::Outcome;

/// Imports Markdown files with YAML front matter as itil records; files imported before are left alone.
#[derive(Parser)]
#[command(name = "markdown-records", version)]
struct Arguments {
    /// The folder of Markdown files, read with its subfolders
    folder: PathBuf,
    /// The mapping file (TOML): which files become which types, and their title, fields and links
    #[arg(long)]
    mapping: PathBuf,
    /// The database file, passed on to itil as --db
    #[arg(long)]
    db: Option<PathBuf>,
    /// The itil binary to run
    #[arg(long, default_value = "itil")]
    itil: PathBuf,
}

fn main() -> ExitCode {
    let arguments = Arguments::parse();
    match run(arguments) {
        Ok(Outcome::Clean) => ExitCode::SUCCESS,
        Ok(Outcome::WithProblems) => ExitCode::FAILURE,
        Err(error) => {
            eprintln!("error: {error:#}");
            ExitCode::FAILURE
        }
    }
}

fn run(arguments: Arguments) -> anyhow::Result<Outcome> {
    let mapping = Mapping::read(&arguments.mapping)?;
    let itil = Itil::new(arguments.itil, arguments.db);
    import::import_folder(&arguments.folder, &mapping, &itil)
}
