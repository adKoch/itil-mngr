//! `itil status`: the dashboard, each of its views with the records it finds now (REQ-002 §2.6, TSK-039).

mod report;

use clap::Args as ClapArgs;
use kernel::View;
use storage::{Database, RecordQueryError, ViewsError};

use crate::commands::views::saved_query;
use crate::context::Context;
use crate::failure::Failure;

use self::report::{Dashboard, Outcome, Section};

#[derive(ClapArgs)]
pub struct Args {}

pub fn run(_args: Args, context: &Context) -> Result<(), Failure> {
    let database = context.open_database()?.database;
    let runner = Runner::new(&database, context)?;
    let sections = dashboard_views(&database)?
        .into_iter()
        .map(|view| runner.section(view))
        .collect::<Result<Vec<_>, _>>()?;
    context.print(&Dashboard::new(sections))
}

/// The views the dashboard shows: every view, in the order added.
fn dashboard_views(database: &Database) -> Result<Vec<View>, Failure> {
    let views = database.views().map_err(views_failure)?;
    Ok(views.views().to_vec())
}

/// Runs each view of the dashboard for whoever runs the command.
struct Runner<'r> {
    database: &'r Database,
    context: &'r Context,
    me_named: bool,
}

impl<'r> Runner<'r> {
    fn new(database: &'r Database, context: &'r Context) -> Result<Self, Failure> {
        let me_named = context.me(database)?.is_some();
        Ok(Runner {
            database,
            context,
            me_named,
        })
    }

    /// A view that compares with me is skipped while nobody is named, so the other views still show.
    fn section(&self, view: View) -> Result<Section, Failure> {
        let outcome = if view.query.tests_me() && !self.me_named {
            Outcome::SkippedWithoutMe
        } else {
            self.outcome_of(&view)?
        };
        Ok(Section { view, outcome })
    }

    /// A view refused when it runs (a type changed since it was added, a query over its bounds once me's groups
    /// are put in) is noted in its place; only a storage failure fails the command.
    fn outcome_of(&self, view: &View) -> Result<Outcome, Failure> {
        let query = match saved_query(self.database, &view.key, self.context) {
            Ok(query) => query,
            Err(Failure::Rejected { message, .. }) => return Ok(Outcome::Refused(message)),
            Err(other) => return Err(other),
        };
        match self.database.query_records(&query) {
            Ok(records) => Ok(Outcome::Records(records)),
            Err(RecordQueryError::Refused(error)) => {
                Ok(Outcome::Refused(format!("view \"{}\": {error}", view.key)))
            }
            Err(RecordQueryError::Storage(error)) => Err(Failure::Refused(error)),
        }
    }
}

fn views_failure(error: ViewsError) -> Failure {
    match error {
        ViewsError::Storage(error) => Failure::Refused(error),
        refused => Failure::rejected(refused.to_string(), Vec::new()),
    }
}
