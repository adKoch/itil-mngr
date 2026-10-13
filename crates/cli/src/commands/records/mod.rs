//! `itil record`: create, show, change, move, list and trace records (TSK-012).

mod builtin_options;
mod change;
mod create;
mod given_twice;
mod history;
mod list;
mod lookup;
mod output;
mod show;
mod values;

use clap::{Args as ClapArgs, Subcommand};

use crate::context::Context;
use crate::failure::Failure;

#[derive(ClapArgs)]
pub struct Args {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Create a record of a type and print its key
    Create(create::Args),
    /// Show one record
    Show(show::Args),
    /// Change the title, description, tags, built-in values or fields of a record
    Set(change::SetArgs),
    /// Move a record to another state of its workflow
    Move(change::MoveArgs),
    /// List records, optionally filtered
    List(list::Args),
    /// Show the events of a record, oldest first
    History(history::Args),
}

pub fn run(args: Args, context: &Context) -> Result<(), Failure> {
    match args.command {
        Command::Create(args) => create::run(args, context),
        Command::Show(args) => show::run(args, context),
        Command::Set(args) => change::set(args, context),
        Command::Move(args) => change::move_to(args, context),
        Command::List(args) => list::run(args, context),
        Command::History(args) => history::run(args, context),
    }
}
