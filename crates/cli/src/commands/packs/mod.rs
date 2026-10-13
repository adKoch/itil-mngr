//! `itil pack`: export the trait library, the type catalog and the views to TOML, and import them into another
//! database, so a setup can be kept in a repository and shared (REQ-001 §2.7, REQ-002 §2.6).

mod file;
mod report;

use std::io::Write;
use std::path::{Path, PathBuf};

use clap::{Args as ClapArgs, Subcommand};
use storage::{ImportConflict, ImportError, Pack, ViewsError};

use crate::context::Context;
use crate::failure::Failure;

use self::file::{STANDARD_STREAM, Setup, pack_text, read_pack_file};
use self::report::{Exported, ImportOutcome};

#[derive(ClapArgs)]
pub struct Args {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Write every trait (with its origin), type and view to a TOML file; - writes to stdout
    Export { file: PathBuf },
    /// Add the traits, types and views of an exported file, all or nothing; - reads stdin
    Import { file: PathBuf },
}

pub fn run(args: Args, context: &Context) -> Result<(), Failure> {
    match args.command {
        Command::Export { file } if file == Path::new(STANDARD_STREAM) => export_to_stdout(context),
        Command::Export { file } => export_to_file(context, &file),
        Command::Import { file } => import(context, &file),
    }
}

/// Stdout holds only the TOML, also with --json, so it can be piped into a file or another import.
fn export_to_stdout(context: &Context) -> Result<(), Failure> {
    let text = pack_text(&stored_setup(context)?)?;
    Ok(std::io::stdout().write_all(text.as_bytes())?)
}

/// An existing file is replaced, so an export kept in a repository is refreshed in place.
fn export_to_file(context: &Context, path: &Path) -> Result<(), Failure> {
    let setup = stored_setup(context)?;
    std::fs::write(path, pack_text(&setup)?).map_err(|error| unwritable(path, &error))?;
    context.print(&Exported::new(path, &setup))
}

fn stored_setup(context: &Context) -> Result<Setup, Failure> {
    let database = context.open_database()?.database;
    let pack = Pack {
        traits: database.trait_library()?.traits().to_vec(),
        types: database.type_catalog()?.types().to_vec(),
    };
    let views = database.views().map_err(views_failure)?.views().to_vec();
    Ok(Setup { pack, views })
}

fn import(context: &Context, path: &Path) -> Result<(), Failure> {
    let setup = read_pack_file(path)?;
    let mut database = context.open_database()?.database;
    let imported = database
        .import_pack_with_views(&setup.pack, &setup.views, &context.now())
        .map_err(refusal)?;
    context.print(&ImportOutcome(imported))
}

fn refusal(error: ImportError) -> Failure {
    match error {
        ImportError::Conflicts(conflicts) => conflicting(&conflicts),
        ImportError::StoredViews(error) => views_failure(error),
        ImportError::Storage(error) => Failure::Refused(error),
    }
}

fn conflicting(conflicts: &[ImportConflict]) -> Failure {
    let problems = conflicts.iter().map(ToString::to_string).collect();
    Failure::rejected("the import is refused; nothing changed", problems)
}

fn views_failure(error: ViewsError) -> Failure {
    match error {
        ViewsError::Refused(refusal) => Failure::rejected(refusal.to_string(), Vec::new()),
        ViewsError::Storage(error) => Failure::Refused(error),
    }
}

fn unwritable(path: &Path, error: &std::io::Error) -> Failure {
    let message = format!("cannot write {}: {error}", path.display());
    Failure::rejected(message, Vec::new())
}
