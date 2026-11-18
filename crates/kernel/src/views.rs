//! Saved views (REQ-002 §2.6): a query kept in the database under a key, so everyone who runs the view runs the same
//! query. A view is checked against the types when it is added; it is planned again each time it runs.

mod error;

#[cfg(test)]
mod tests;

use jiff::Timestamp;
use serde::{Deserialize, Serialize};

use crate::query::{Operand, Query, Running, Test};
use crate::traits::TraitLibrary;
use crate::types::TypeCatalog;

pub use error::ViewError;

/// Stands in for me, and for me's one group, while a view is checked: only the kind of what they are compared with
/// matters then.
const ANY_USER: &str = "me";
const ANY_GROUP: &str = "group";

/// A saved query; the file a view is added from and the stored row hold the same keys.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct View {
    pub key: String,
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub query: Query,
    /// The values a text row shows besides the record's key, state and title (TSK-058); a view stored before
    /// columns existed reads back without any, and is written back without the key.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub columns: Vec<Operand>,
}

impl View {
    /// The kind of the schema event that adds a view; its payload is the view.
    pub const ADDED: &'static str = "view_added";
    /// The kind of the schema event that removes a view; its payload is the view removed.
    pub const REMOVED: &'static str = "view_removed";

    pub fn new(key: &str, name: &str, query: Query) -> Self {
        View {
            key: key.to_owned(),
            name: name.to_owned(),
            description: String::new(),
            query,
            columns: Vec::new(),
        }
    }

    /// The view with these columns in its text rows.
    pub fn showing(mut self, columns: Vec<Operand>) -> Self {
        self.columns = columns;
        self
    }
}

/// The views of a database, in the order added.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Views {
    views: Vec<View>,
}

impl Views {
    pub fn new() -> Self {
        Views::default()
    }

    pub fn views(&self) -> &[View] {
        &self.views
    }

    pub fn get(&self, key: &str) -> Option<&View> {
        self.views.iter().find(|view| view.key == key)
    }

    /// Accepts a view whose key is one word not in use, whose name is not blank, whose query the types accept and
    /// whose columns are values of the types it queries; returns it as kept.
    pub fn add(
        &mut self,
        view: View,
        catalog: &TypeCatalog,
        library: &TraitLibrary,
    ) -> Result<&View, ViewError> {
        check_query(&view, catalog, library)?;
        check_columns(&view, catalog, library)?;
        self.add_stored(view)
    }

    /// Accepts a stored view without planning its query: a type or trait changed since may refuse it, and the view
    /// then fails when it runs, not when the views are read.
    pub fn add_stored(&mut self, view: View) -> Result<&View, ViewError> {
        check_names(&view)?;
        if self.get(&view.key).is_some() {
            return Err(ViewError::KeyInUse { key: view.key });
        }
        self.views.push(view);
        Ok(&self.views[self.views.len() - 1])
    }

    /// Takes the view out and returns it.
    pub fn remove(&mut self, key: &str) -> Result<View, ViewError> {
        let position = self.views.iter().position(|view| view.key == key);
        let unknown = || ViewError::Unknown {
            key: key.to_owned(),
        };
        let position = position.ok_or_else(unknown)?;
        Ok(self.views.remove(position))
    }
}

fn check_query(
    view: &View,
    catalog: &TypeCatalog,
    library: &TraitLibrary,
) -> Result<(), ViewError> {
    let refused = |error| ViewError::Query {
        key: view.key.clone(),
        error,
    };
    let query = view.query.resolve(&anyone_any_time()).map_err(refused)?;
    query.plan(catalog, library).map_err(refused)?;
    Ok(())
}

/// A view shows at most this many columns, so a view file or an imported pack cannot make every `status` print rows
/// of any width; a query's parts are bounded likewise (`query/bounds.rs`).
pub const MOST_COLUMNS: usize = 10;

/// A column is accepted where a condition on it would be: a value one of the queried types has. Like the query, the
/// columns of a stored view are not checked again when read back.
fn check_columns(
    view: &View,
    catalog: &TypeCatalog,
    library: &TraitLibrary,
) -> Result<(), ViewError> {
    check_column_count(view)?;
    let refused = |error| ViewError::Column {
        key: view.key.clone(),
        error,
    };
    let queried_types = Query {
        types: view.query.types.clone(),
        ..Query::default()
    };
    for column in &view.columns {
        let showing = queried_types.clone().with(column.clone(), Test::Present);
        showing.plan(catalog, library).map_err(refused)?;
    }
    Ok(())
}

fn check_column_count(view: &View) -> Result<(), ViewError> {
    if view.columns.len() <= MOST_COLUMNS {
        return Ok(());
    }
    let key = view.key.clone();
    let most = MOST_COLUMNS;
    Err(ViewError::TooManyColumns { key, most })
}

/// Who runs a view while it is checked: a stand-in user in one stand-in group, at the Unix epoch, so that a time
/// relative to now is read and a `my_groups` is compared with a text.
fn anyone_any_time() -> Running {
    Running {
        me: Some(ANY_USER.to_owned()),
        groups: vec![ANY_GROUP.to_owned()],
        now: Timestamp::UNIX_EPOCH,
    }
}

fn check_names(view: &View) -> Result<(), ViewError> {
    let key = view.key.clone();
    if key.trim().is_empty() {
        return Err(ViewError::BlankKey);
    }
    if key.chars().any(char::is_whitespace) {
        return Err(ViewError::KeyWithSpace { key });
    }
    if view.name.trim().is_empty() {
        return Err(ViewError::BlankName { key });
    }
    Ok(())
}
