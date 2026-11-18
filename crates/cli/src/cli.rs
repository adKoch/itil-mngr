use std::path::PathBuf;

use clap::{Parser, Subcommand};

use crate::commands::builtin;
use crate::commands::indexes;
use crate::commands::reservations;
use crate::commands::scopes;
use crate::commands::status;
use crate::commands::views;
use crate::commands::{db, links, packs, records, traits, types};
use crate::commands::{groups, users};
use crate::context::{Context, Format, GlobalOptions};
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
    /// Print times in UTC, not in the local zone; ITIL_UTC=1 does the same
    #[arg(long, global = true)]
    utc: bool,
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand)]
pub enum Command {
    /// Create or inspect the database
    Db(db::Args),
    /// Manage traits
    #[command(name = "trait")]
    Trait(traits::Args),
    /// Manage record types
    #[command(name = "type")]
    Type(types::Args),
    /// Create and change records
    Record(records::Args),
    /// Link records
    Link(links::Args),
    /// Export traits and types to TOML, or import them
    Pack(packs::Args),
    /// Manage the scopes records may be given
    Scope(scopes::Args),
    /// Turn the built-in traits scope, assignment and due off, on or enforced
    Builtin(builtin::Args),
    /// Manage the users records can be assigned to
    User(users::Args),
    /// Manage groups and their members
    Group(groups::Args),
    /// Index fields so queries on them stay fast
    Index(indexes::Args),
    /// Save queries as views and manage them
    View(views::Args),
    /// Show the dashboard: each of its views with the records it finds now
    Status(status::Args),
    /// Reserve a record for a time window and print the new reservation's key
    Reserve(reservations::ReserveArgs),
    /// End a reservation now, so its resource is free
    Release(reservations::ReleaseArgs),
    /// Move the end of a reservation: --for adds to it, --until replaces it
    Extend(reservations::ExtendArgs),
}

impl Cli {
    pub fn global_options(&self) -> GlobalOptions {
        let format = if self.json {
            Format::Json
        } else {
            Format::Human
        };
        GlobalOptions {
            explicit_path: self.database.clone(),
            format,
            utc: self.utc,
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
            Command::Pack(args) => packs::run(args, context),
            Command::Scope(args) => scopes::run(args, context),
            Command::Builtin(args) => builtin::run(args, context),
            Command::User(args) => users::run(args, context),
            Command::Group(args) => groups::run(args, context),
            Command::Index(args) => indexes::run(args, context),
            Command::View(args) => views::run(args, context),
            Command::Status(args) => status::run(args, context),
            Command::Reserve(args) => reservations::reserve(args, context),
            Command::Release(args) => reservations::release(args, context),
            Command::Extend(args) => reservations::extend(args, context),
        }
    }
}
