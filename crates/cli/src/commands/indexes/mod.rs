//! `itil index`: add, list and remove indexes on fields, so queries on them stay fast (REQ-002 §2.3).

mod report;

use clap::{Args as ClapArgs, Subcommand};
use storage::IndexError;

use crate::context::Context;
use crate::failure::Failure;

use self::report::{IndexChanged, IndexList};

#[derive(ClapArgs)]
pub struct Args {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// List the indexed values: the built-in ones, then the fields
    List,
    /// Index a field of a type, e.g. `index add configuration_item`
    Add(FieldArgs),
    /// Remove a field's index; queries on the field still work
    Remove(FieldArgs),
}

#[derive(ClapArgs)]
struct FieldArgs {
    /// The field's name
    field: String,
}

pub fn run(args: Args, context: &Context) -> Result<(), Failure> {
    match args.command {
        Command::List => list_indexes(context),
        Command::Add(added) => add_index(context, &added.field),
        Command::Remove(removed) => remove_index(context, &removed.field),
    }
}

fn list_indexes(context: &Context) -> Result<(), Failure> {
    let database = context.open_database()?.database;
    let indexes = database.indexes()?;
    context.print(&IndexList::new(indexes))
}

fn add_index(context: &Context, field: &str) -> Result<(), Failure> {
    let mut database = context.open_database()?.database;
    database.add_index(field).map_err(failure_of)?;
    context.print(&IndexChanged::added(field))
}

fn remove_index(context: &Context, field: &str) -> Result<(), Failure> {
    let mut database = context.open_database()?.database;
    database.remove_index(field).map_err(failure_of)?;
    context.print(&IndexChanged::removed(field))
}

/// A refused index is a refusal of the owner's input (exit code 1) like a storage error.
fn failure_of(error: IndexError) -> Failure {
    match error {
        IndexError::Storage(storage) => Failure::Refused(storage),
        refusal => Failure::rejected(refusal.to_string(), Vec::new()),
    }
}
