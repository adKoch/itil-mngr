//! `itil record`: create, show, change, move, list, trace and relate records (TSK-012, TSK-040).

mod builtin_options;
mod change;
mod create;
mod given_twice;
mod history;
mod list;
mod lookup;
mod output;
mod related;
mod show;
mod values;

use clap::{Args as ClapArgs, Subcommand};

use crate::context::Context;
use crate::failure::Failure;

pub use self::output::record_rows;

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
    /// List the open records that share the record's service, configuration item or scope
    Related(related::Args),
}

pub fn run(args: Args, context: &Context) -> Result<(), Failure> {
    match args.command {
        Command::Create(args) => create::run(args, context),
        Command::Show(args) => show::run(args, context),
        Command::Set(args) => change::set(args, context),
        Command::Move(args) => change::move_to(args, context),
        Command::List(args) => list::run(args, context),
        Command::History(args) => history::run(args, context),
        Command::Related(args) => related::run(args, context),
    }
}
