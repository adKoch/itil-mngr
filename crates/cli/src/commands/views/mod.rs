//! `itil view`: add, list, show and remove saved views (REQ-002 §2.6); `record list --view` runs one.

mod file;
mod report;
mod running;

use std::path::PathBuf;

use clap::{Args as ClapArgs, Subcommand};
use storage::ViewsError;

use crate::context::Context;
use crate::failure::Failure;

use self::file::read_view_file;
use self::report::{ViewList, ViewRemoved, ViewShown};

pub use self::running::saved_query;

#[derive(ClapArgs)]
pub struct Args {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// List the views in the order added
    List,
    /// Show a view and its query
    Show { key: String },
    /// Add a view from a TOML file (or a JSON file ending in .json)
    Add { file: PathBuf },
    /// Remove a view
    Remove { key: String },
}

pub fn run(args: Args, context: &Context) -> Result<(), Failure> {
    match args.command {
        Command::List => list_views(context),
        Command::Show { key } => show_view(context, &key),
        Command::Add { file } => add_view(context, file),
        Command::Remove { key } => remove_view(context, &key),
    }
}

fn list_views(context: &Context) -> Result<(), Failure> {
    let database = context.open_database()?.database;
    let views = database.views().map_err(failure_of)?;
    context.print(&ViewList::new(views.views()))
}

fn show_view(context: &Context, key: &str) -> Result<(), Failure> {
    let database = context.open_database()?.database;
    let view = running::stored_view(&database, key)?;
    context.print(&ViewShown::shown(view))
}

fn add_view(context: &Context, file: PathBuf) -> Result<(), Failure> {
    let view = read_view_file(&file)?;
    let mut database = context.open_database()?.database;
    let added = database
        .add_view(view, &context.now())
        .map_err(failure_of)?;
    context.print(&ViewShown::added(added))
}

fn remove_view(context: &Context, key: &str) -> Result<(), Failure> {
    let mut database = context.open_database()?.database;
    let removed = database
        .remove_view(key, &context.now())
        .map_err(failure_of)?;
    context.print(&ViewRemoved::new(removed))
}

/// A view the kernel refuses is a refusal of the owner's input (exit code 1) like a storage error.
fn failure_of(error: ViewsError) -> Failure {
    match error {
        ViewsError::Refused(refusal) => Failure::rejected(refusal.to_string(), Vec::new()),
        ViewsError::Storage(storage) => Failure::Refused(storage),
    }
}
