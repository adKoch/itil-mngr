use clap::{Args as ClapArgs, Subcommand};
use serde_json::{Value, json};

use crate::context::Context;
use crate::failure::Failure;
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
}

pub fn run(args: Args, context: &Context) -> Result<(), Failure> {
    match args.command {
        Command::Info => show_info(context),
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
