//! `itil scope`: add and list the scopes a record's built-in scope may take (REQ-002 §2.1).

mod report;

use clap::{Args as ClapArgs, Subcommand};
use kernel::Scope;
use storage::ScopesError;

use crate::context::Context;
use crate::failure::Failure;

use self::report::{ScopeAdded, ScopeList};

#[derive(ClapArgs)]
pub struct Args {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// List the scopes in the order added
    List,
    /// Add a scope, e.g. `scope add checkout --name "Checkout platform"`
    Add(AddArgs),
}

#[derive(ClapArgs)]
struct AddArgs {
    /// The key records hold as their scope: one word
    key: String,
    /// The name people read
    #[arg(long)]
    name: String,
    /// What the scope covers
    #[arg(long, default_value = "")]
    description: String,
}

pub fn run(args: Args, context: &Context) -> Result<(), Failure> {
    match args.command {
        Command::List => list_scopes(context),
        Command::Add(added) => add_scope(context, &added),
    }
}

fn list_scopes(context: &Context) -> Result<(), Failure> {
    let database = context.open_database()?.database;
    let scopes = database.scopes().map_err(failure_of)?;
    context.print(&ScopeList::new(scopes.scopes()))
}

fn add_scope(context: &Context, added: &AddArgs) -> Result<(), Failure> {
    let scope = Scope::new(&added.key, &added.name).with_description(&added.description);
    let mut database = context.open_database()?.database;
    let kept = database
        .add_scope(scope, &context.now())
        .map_err(failure_of)?;
    context.print(&ScopeAdded::new(kept))
}

/// A scope the kernel refuses is a refusal of the owner's input (exit code 1) like a storage error.
fn failure_of(error: ScopesError) -> Failure {
    match error {
        ScopesError::Refused(refusal) => Failure::rejected(refusal.to_string(), Vec::new()),
        ScopesError::Storage(storage) => Failure::Refused(storage),
    }
}
