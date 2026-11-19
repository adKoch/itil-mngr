//! `itil status`: the dashboard, each of its views with the records it finds now; `itil status set` picks its views
//! (REQ-002 §2.6, TSK-039).

mod dashboard;
mod report;

use clap::{Args as ClapArgs, Subcommand};
use kernel::{ViewError, Views};

use crate::context::Context;
use crate::failure::Failure;

use self::dashboard::dashboard_sections;
use self::report::{Dashboard, DashboardSet};

#[derive(ClapArgs)]
pub struct Args {
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Subcommand)]
enum Command {
    /// Show these views, in this order, on the dashboard; until set it shows every view
    Set {
        #[arg(required = true, value_name = "VIEW")]
        views: Vec<String>,
    },
}

pub fn run(args: Args, context: &Context) -> Result<(), Failure> {
    match args.command {
        None => show_dashboard(context),
        Some(Command::Set { views }) => set_dashboard(context, views),
    }
}

fn show_dashboard(context: &Context) -> Result<(), Failure> {
    let database = context.open_database()?.database;
    let sections = dashboard_sections(&database, context)?;
    context.print(&Dashboard::new(sections, context.time_writer()))
}

/// Refused, changing nothing, when a key names no view or is given twice.
fn set_dashboard(context: &Context, keys: Vec<String>) -> Result<(), Failure> {
    let mut database = context.open_database()?.database;
    let views = database.views()?;
    check_dashboard(&views, &keys)?;
    database.set_dashboard(&keys)?;
    context.print(&DashboardSet::new(keys))
}

fn check_dashboard(views: &Views, keys: &[String]) -> Result<(), Failure> {
    let problems: Vec<String> = keys
        .iter()
        .enumerate()
        .filter_map(|(position, key)| key_problem(views, &keys[..position], key))
        .collect();
    match problems.as_slice() {
        [] => Ok(()),
        [one] => Err(Failure::rejected(one.clone(), Vec::new())),
        _ => Err(Failure::rejected("the dashboard is refused", problems)),
    }
}

fn key_problem(views: &Views, earlier: &[String], key: &str) -> Option<String> {
    if views.get(key).is_none() {
        let key = key.to_owned();
        return Some(ViewError::Unknown { key }.to_string());
    }
    let twice = earlier.iter().any(|given| given == key);
    twice.then(|| format!("view \"{key}\" is given twice"))
}
