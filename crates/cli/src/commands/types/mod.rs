//! `itil type`: add, list, show, describe and edit record types (REQ-001 §2.3, §2.8; REQ-002 §2.8).

mod edit;
mod report;
mod schema;
mod source;

use std::path::{Path, PathBuf};

use clap::{Args as ClapArgs, Subcommand};
use kernel::RecordType;
use storage::Database;

use crate::context::Context;
use crate::failure::Failure;

use report::{TypeAdded, TypeDetail, TypeList};
use schema::TypeSchema;

#[derive(ClapArgs)]
pub struct Args {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// List the types with their prefixes
    List,
    /// Show a type: traits, own fields, workflow and required_on rules
    Show {
        /// The key of the type, for example `change`
        key: String,
    },
    /// Add a type from a TOML file (a `.json` file is read as JSON)
    Add {
        /// The file that describes the type
        file: PathBuf,
    },
    /// Print the JSON Schema of the records of a type
    Describe {
        /// The key of the type, for example `change`
        key: String,
    },
    /// Extend a type, pack types included; its records keep their values
    Edit {
        /// The key of the type, for example `change`
        key: String,
        /// The key of a library trait the type starts to use
        #[arg(long)]
        add_trait: String,
    },
}

pub fn run(args: Args, context: &Context) -> Result<(), Failure> {
    match args.command {
        Command::List => list_types(context),
        Command::Show { key } => show_type(&key, context),
        Command::Add { file } => add_type(&file, context),
        Command::Edit { key, add_trait } => edit::add_trait(&key, &add_trait, context),
        Command::Describe { key } => describe_type(&key, context),
    }
}

fn list_types(context: &Context) -> Result<(), Failure> {
    let catalog = context.open_database()?.database.type_catalog()?;
    context.print(&TypeList(catalog.types().to_vec()))
}

fn show_type(key: &str, context: &Context) -> Result<(), Failure> {
    let record_type = find_type(key, context)?;
    context.print(&TypeDetail(record_type))
}

fn add_type(file: &Path, context: &Context) -> Result<(), Failure> {
    let record_type = source::read_type_file(file)?;
    let mut opened = context.open_database()?;
    opened
        .database
        .add_type(record_type.clone(), &context.now())?;
    context.print(&TypeAdded(record_type))
}

fn describe_type(key: &str, context: &Context) -> Result<(), Failure> {
    let database = context.open_database()?.database;
    let record_type = find_type_in(key, &database)?;
    let library = database.trait_library()?;
    let fields = record_type.fields(&library).map_err(unusable_type)?;
    context.print(&TypeSchema::new(&record_type, &fields))
}

fn find_type(key: &str, context: &Context) -> Result<RecordType, Failure> {
    find_type_in(key, &context.open_database()?.database)
}

fn find_type_in(key: &str, database: &Database) -> Result<RecordType, Failure> {
    let catalog = database.type_catalog()?;
    match catalog.get(key) {
        Some(found) => Ok(found.clone()),
        None => Err(Failure::rejected(format!("no type \"{key}\""), Vec::new())),
    }
}

/// Stored types were checked when added, so this only happens when the file was changed by hand.
fn unusable_type(cause: kernel::TypeError) -> Failure {
    Failure::rejected(cause.to_string(), Vec::new())
}
