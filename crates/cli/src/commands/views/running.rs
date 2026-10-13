//! Running a view: its stored query, with me, me's groups and the time put in for whoever runs the command, and when.

use jiff::Timestamp;
use kernel::{Query, QueryError, Running, View, ViewError};
use storage::Database;

use crate::context::Context;
use crate::failure::Failure;

use super::failure_of;

/// How to name me, shown when a view compares with me and nobody is named (`db/settings.rs` says the same).
const HOW_TO_SET_ME: &str = "set ITIL_USER or run `itil db set me <user>`";

/// The view's query, ready for `query_records`; refused when the view is unknown, compares with me or me's groups
/// and nobody is named, or holds a time relative to now that cannot be read.
pub fn saved_query(database: &Database, key: &str, context: &Context) -> Result<Query, Failure> {
    let view = stored_view(database, key)?;
    let running = running_now(database, context)?;
    view.query
        .resolve(&running)
        .map_err(|error| refusal_of(&view, error))
}

pub(super) fn stored_view(database: &Database, key: &str) -> Result<View, Failure> {
    let views = database.views().map_err(failure_of)?;
    let unknown = || {
        let key = key.to_owned();
        failure_of(ViewError::Unknown { key }.into())
    };
    views.get(key).cloned().ok_or_else(unknown)
}

/// Who runs the command, the groups that user is a member of, and the time from the context's clock.
fn running_now(database: &Database, context: &Context) -> Result<Running, Failure> {
    let me = context.me(database)?.map(|me| me.user);
    let groups = match &me {
        Some(user) => database.people()?.groups_of(user),
        None => Vec::new(),
    };
    let now: Timestamp = context
        .now()
        .parse()
        .expect("the context's clock gives an RFC 3339 time");
    Ok(Running { me, groups, now })
}

fn refusal_of(view: &View, error: QueryError) -> Failure {
    let message = match error {
        QueryError::MeNotSet => {
            format!(
                "view \"{}\" compares with me, who is not set; {HOW_TO_SET_ME}",
                view.key
            )
        }
        other => format!("view \"{}\": {other}", view.key),
    };
    Failure::rejected(message, Vec::new())
}
