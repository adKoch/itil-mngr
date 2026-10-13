//! `itil group`: add, list and show groups, and add users to them (REQ-002 §2.1).

mod report;

use clap::{Args as ClapArgs, Subcommand};

use crate::commands::users::failure_of;
use crate::context::Context;
use crate::failure::Failure;

use self::report::{GroupDetail, GroupList};

#[derive(ClapArgs)]
pub struct Args {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// List the groups with their number of members
    List,
    /// Show a group and its members
    Show { key: String },
    /// Add a group; the key is what a record's assignment group holds
    Add {
        key: String,
        /// A display name, for example "Database admins"
        #[arg(long)]
        name: Option<String>,
    },
    /// Add a user to a group
    AddMember { group: String, user: String },
}

pub fn run(args: Args, context: &Context) -> Result<(), Failure> {
    match args.command {
        Command::List => list_groups(context),
        Command::Show { key } => show_group(context, &key),
        Command::Add { key, name } => add_group(context, &key, name.as_deref()),
        Command::AddMember { group, user } => add_member(context, &group, &user),
    }
}

fn list_groups(context: &Context) -> Result<(), Failure> {
    let people = context.open_database()?.database.people()?;
    context.print(&GroupList::new(people.groups()))
}

fn show_group(context: &Context, key: &str) -> Result<(), Failure> {
    let people = context.open_database()?.database.people()?;
    let detail = GroupDetail::of(&people, key).ok_or_else(|| unknown_group(key))?;
    context.print(&detail)
}

fn add_group(context: &Context, key: &str, name: Option<&str>) -> Result<(), Failure> {
    let mut opened = context.open_database()?;
    let group = kernel::Group::new(key, name);
    opened
        .database
        .add_group(group, &context.now())
        .map_err(failure_of)?;
    show_group(context, key)
}

fn add_member(context: &Context, group: &str, user: &str) -> Result<(), Failure> {
    let mut opened = context.open_database()?;
    opened
        .database
        .add_group_member(group, user, &context.now())
        .map_err(failure_of)?;
    show_group(context, group)
}

fn unknown_group(key: &str) -> Failure {
    Failure::rejected(format!("there is no group \"{key}\""), Vec::new())
}
