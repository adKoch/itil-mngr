//! Running the dashboard's views for whoever runs the command, each as `record list --view` runs it.

use kernel::{View, ViewError, Views};
use storage::{Database, RecordQueryError};

use crate::commands::views::saved_query;
use crate::context::Context;
use crate::failure::Failure;

use super::report::{Outcome, Section};

/// The views set by `itil status set`, in that order, or every view in the order added while none is set. A view
/// removed since it was set is noted in its place.
pub fn dashboard_sections(database: &Database, context: &Context) -> Result<Vec<Section>, Failure> {
    let views = database.views()?;
    let runner = Runner::new(database, context)?;
    let keys = match database.settings()?.dashboard {
        Some(keys) => keys,
        None => every_key(&views),
    };
    keys.iter()
        .map(|key| match views.get(key) {
            Some(view) => runner.section(view),
            None => Ok(removed(key)),
        })
        .collect()
}

fn every_key(views: &Views) -> Vec<String> {
    views.views().iter().map(|view| view.key.clone()).collect()
}

fn removed(key: &str) -> Section {
    let unknown = ViewError::Unknown {
        key: key.to_owned(),
    };
    Section {
        key: key.to_owned(),
        name: key.to_owned(),
        outcome: Outcome::Refused(unknown.to_string()),
        columns: Vec::new(),
    }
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
    fn section(&self, view: &View) -> Result<Section, Failure> {
        let outcome = if view.query.tests_me() && !self.me_named {
            Outcome::SkippedWithoutMe
        } else {
            self.outcome_of(view)?
        };
        let (key, name) = (view.key.clone(), view.name.clone());
        let columns = view.columns.clone();
        Ok(Section {
            key,
            name,
            outcome,
            columns,
        })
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
