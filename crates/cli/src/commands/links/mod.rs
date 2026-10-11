//! `itil link`: connect records with named relations (ADR-004).

mod reports;

use clap::{Args as ClapArgs, Subcommand};

use crate::context::Context;
use crate::failure::Failure;

use reports::{LinkChanged, LinksListed};

#[derive(ClapArgs)]
pub struct Args {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Link a record to another one, e.g. `link add INC-1 caused_by CHG-3`
    Add(LinkArgs),
    /// Remove a link
    Remove(LinkArgs),
    /// List the links a record starts (outgoing) and receives (incoming)
    List {
        /// The record's key or id
        record: String,
    },
}

#[derive(ClapArgs)]
struct LinkArgs {
    /// The record the link starts at (key or id)
    source: String,
    /// One of: caused_by, resolves, depends_on, affects, duplicates, relates_to
    kind: String,
    /// The record the link points to (key or id)
    target: String,
}

pub fn run(args: Args, context: &Context) -> Result<(), Failure> {
    match args.command {
        Command::Add(link) => add(&link, context),
        Command::Remove(link) => remove(&link, context),
        Command::List { record } => list(&record, context),
    }
}

fn add(link: &LinkArgs, context: &Context) -> Result<(), Failure> {
    let mut database = context.open_database()?.database;
    database.add_link(&link.source, &link.kind, &link.target, &context.now())?;
    context.print(&LinkChanged::added(&database, link)?)
}

fn remove(link: &LinkArgs, context: &Context) -> Result<(), Failure> {
    let mut database = context.open_database()?.database;
    database.remove_link(&link.source, &link.kind, &link.target, &context.now())?;
    context.print(&LinkChanged::removed(&database, link)?)
}

fn list(record: &str, context: &Context) -> Result<(), Failure> {
    let database = context.open_database()?.database;
    let links = database.links_of(record)?;
    context.print(&LinksListed::new(&database.record(record)?.key, links))
}
