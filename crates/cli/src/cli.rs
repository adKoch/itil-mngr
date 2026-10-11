use std::path::PathBuf;

use clap::{Parser, Subcommand};

use crate::commands::{db, links, records, traits, types};
use crate::context::{Context, DatabaseOptions, Format};
use crate::failure::Failure;

/// A lightweight, local ITSM tool built on a trait-based metamodel.
#[derive(Parser)]
#[command(name = "itil", version)]
pub struct Cli {
    /// The database file; without it ITIL_DB is used, then the default path
    #[arg(long = "db", global = true, value_name = "PATH")]
    database: Option<PathBuf>,
    /// Print one JSON object on stdout; errors become one JSON object on stderr
    #[arg(long, global = true)]
    json: bool,
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand)]
pub enum Command {
    /// Inspect the database
    Db(db::Args),
    /// Manage traits (not built yet)
    #[command(name = "trait")]
    Trait(traits::Args),
    /// Manage record types (not built yet)
    #[command(name = "type")]
    Type(types::Args),
    /// Create and change records (not built yet)
    Record(records::Args),
    /// Link records (not built yet)
    Link(links::Args),
}

impl Cli {
    pub fn database_options(&self) -> DatabaseOptions {
        let format = if self.json {
            Format::Json
        } else {
            Format::Human
        };
        DatabaseOptions {
            explicit_path: self.database.clone(),
            format,
        }
    }
}

impl Command {
    pub fn run(self, context: &Context) -> Result<(), Failure> {
        match self {
            Command::Db(args) => db::run(args, context),
            Command::Trait(args) => traits::run(args, context),
            Command::Type(args) => types::run(args, context),
            Command::Record(args) => records::run(args, context),
            Command::Link(args) => links::run(args, context),
        }
    }
}
