//! Running a view: its stored query, with me put in for whoever runs the command.

use kernel::{Query, QueryError, View, ViewError};
use storage::Database;

use crate::context::Context;
use crate::failure::Failure;

use super::failure_of;

/// How to name me, shown when a view compares with me and nobody is named (`db/settings.rs` says the same).
const HOW_TO_SET_ME: &str = "set ITIL_USER or run `itil db set me <user>`";

/// The view's query, ready for `query_records`; refused when the view is unknown or compares with me and nobody is
/// named.
pub fn saved_query(database: &Database, key: &str, context: &Context) -> Result<Query, Failure> {
    let view = stored_view(database, key)?;
    let me = context.me(database)?;
    let user = me.as_ref().map(|me| me.user.as_str());
    view.query
        .resolve_me(user)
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
