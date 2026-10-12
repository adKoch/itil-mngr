use std::path::Path;

use clap::{Args as ClapArgs, Subcommand};
use serde_json::{Value, json};

use crate::context::Context;
use crate::failure::Failure;
use crate::pack::{Contents, Creation, create_database};
use crate::report::Report;

#[derive(ClapArgs)]
pub struct Args {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Show which database file is used and its schema version
    Info,
    /// Create the database file with the ITIL pack; refused when the file exists
    Init {
        /// Create it without traits and types
        #[arg(long)]
        empty: bool,
    },
}

pub fn run(args: Args, context: &Context) -> Result<(), Failure> {
    match args.command {
        Command::Info => show_info(context),
        Command::Init { empty: false } => initialize(Contents::ItilPack, context),
        Command::Init { empty: true } => initialize(Contents::Empty, context),
    }
}

fn show_info(context: &Context) -> Result<(), Failure> {
    let opened = context.open_database()?;
    let info = DatabaseSummary {
        path: opened.path.display().to_string(),
        schema_version: opened.database.schema_version()?,
    };
    context.print(&info)
}

fn initialize(contents: Contents, context: &Context) -> Result<(), Failure> {
    let path = context.database_path()?;
    match create_database(&path, contents, &context.now())? {
        Creation::Created => context.print(&NewDatabase::new(&path, contents)),
        Creation::AlreadyThere => Err(already_there(&path)),
    }
}

fn already_there(path: &Path) -> Failure {
    let message = format!("{} already exists; nothing changed", path.display());
    Failure::rejected(message, Vec::new())
}

struct DatabaseSummary {
    path: String,
    schema_version: usize,
}

impl Report for DatabaseSummary {
    fn human(&self) -> String {
        format!(
            "database: {}\nschema version: {}",
            self.path, self.schema_version
        )
    }

    fn json(&self) -> Value {
        json!({ "path": self.path, "schema_version": self.schema_version })
    }
}

struct NewDatabase {
    path: String,
    with_pack: bool,
}

impl NewDatabase {
    fn new(path: &Path, contents: Contents) -> Self {
        Self {
            path: path.display().to_string(),
            with_pack: matches!(contents, Contents::ItilPack),
        }
    }
}

impl Report for NewDatabase {
    fn human(&self) -> String {
        let contents = if self.with_pack {
            "with the ITIL pack"
        } else {
            "empty: no traits and no types"
        };
        format!("created {} {contents}", self.path)
    }

    fn json(&self) -> Value {
        json!({ "path": self.path, "created": true, "pack": self.with_pack })
    }
}
