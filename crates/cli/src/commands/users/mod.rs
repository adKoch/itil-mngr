//! `itil user`: add, list and show the users records can be assigned to (REQ-002 §2.1).

mod report;

use clap::{Args as ClapArgs, Subcommand};
use storage::PeopleChangeError;

use crate::context::Context;
use crate::failure::Failure;

pub(crate) use self::report::user_line;
use self::report::{UserDetail, UserList};

#[derive(ClapArgs)]
pub struct Args {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// List the users
    List,
    /// Show a user and the groups they are a member of
    Show { key: String },
    /// Add a user; the key is what a record's assignee holds
    Add {
        key: String,
        /// A display name, for example "Adam K"
        #[arg(long)]
        name: Option<String>,
    },
}

pub fn run(args: Args, context: &Context) -> Result<(), Failure> {
    match args.command {
        Command::List => list_users(context),
        Command::Show { key } => show_user(context, &key),
        Command::Add { key, name } => add_user(context, &key, name.as_deref()),
    }
}

/// A kernel refusal of a user or group change is the owner's input to fix (exit code 1); used by `group` too.
pub(crate) fn failure_of(error: PeopleChangeError) -> Failure {
    match error {
        PeopleChangeError::Refused(refusal) => Failure::rejected(refusal.to_string(), Vec::new()),
        PeopleChangeError::Storage(storage) => Failure::Refused(storage),
    }
}

fn list_users(context: &Context) -> Result<(), Failure> {
    let people = context.open_database()?.database.people()?;
    context.print(&UserList::new(people.users()))
}

fn show_user(context: &Context, key: &str) -> Result<(), Failure> {
    let people = context.open_database()?.database.people()?;
    let detail = UserDetail::of(&people, key).ok_or_else(|| unknown_user(key))?;
    context.print(&detail)
}

fn add_user(context: &Context, key: &str, name: Option<&str>) -> Result<(), Failure> {
    let mut opened = context.open_database()?;
    let user = kernel::User::new(key, name);
    opened
        .database
        .add_user(user, &context.now())
        .map_err(failure_of)?;
    show_user(context, key)
}

fn unknown_user(key: &str) -> Failure {
    Failure::rejected(format!("there is no user \"{key}\""), Vec::new())
}
