//! Saved views (REQ-002 §2.6): kept in the `views` table like scopes, each addition and removal a schema event.
//! A view's query is checked against the types when it is added and planned again by `query_records` when it runs.

use kernel::{View, ViewError, Views};
use rusqlite::{Connection, Transaction, TransactionBehavior, params};

use crate::definitions::load_definitions;
use crate::schema_changes::log_schema_change;
use crate::{Database, StorageError};

/// Why a view could not be added, removed or read: the kernel refused it, or storage failed.
#[derive(Debug, thiserror::Error)]
pub enum ViewsError {
    #[error("{0}")]
    Refused(#[from] ViewError),
    #[error(transparent)]
    Storage(#[from] StorageError),
}

impl From<rusqlite::Error> for ViewsError {
    fn from(error: rusqlite::Error) -> Self {
        ViewsError::Storage(error.into())
    }
}

impl Database {
    /// Every view, in the order added; stored JSON with an unknown key is refused (ADR-011).
    pub fn views(&self) -> Result<Views, ViewsError> {
        read_views(&self.connection)
    }

    /// Adds the view once the kernel accepts it against the stored types, and logs a `view_added` schema event,
    /// in one immediate transaction.
    pub fn add_view(&mut self, view: View, at: &str) -> Result<View, ViewsError> {
        // Not `Database::write`: its body can only fail with a `StorageError`, which has no kernel refusal of a view.
        let transaction = self.immediate_transaction()?;
        let definitions = load_definitions(&transaction)?;
        let mut views = read_views(&transaction)?;
        let added = views
            .add(view, &definitions.catalog, &definitions.library)?
            .clone();
        save_view(&transaction, &added, at)?;
        transaction.commit()?;
        Ok(added)
    }

    /// Removes the view and logs a `view_removed` schema event with it, in one immediate transaction.
    pub fn remove_view(&mut self, key: &str, at: &str) -> Result<View, ViewsError> {
        let transaction = self.immediate_transaction()?;
        let removed = read_views(&transaction)?.remove(key)?;
        transaction.execute("DELETE FROM views WHERE name = ?1", params![removed.key])?;
        log_schema_change(&transaction, View::REMOVED, &removed, at)?;
        transaction.commit()?;
        Ok(removed)
    }

    fn immediate_transaction(&mut self) -> rusqlite::Result<Transaction<'_>> {
        self.connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
    }
}

pub(crate) fn read_views(connection: &Connection) -> Result<Views, ViewsError> {
    let mut statement = connection.prepare("SELECT definition FROM views ORDER BY rowid")?;
    let texts = statement
        .query_map([], |row| row.get::<_, String>(0))?
        .collect::<Result<Vec<_>, _>>()?;
    let mut views = Views::new();
    for text in texts {
        let stored: View = serde_json::from_str(&text).map_err(StorageError::from)?;
        views.add_stored(stored)?;
    }
    Ok(views)
}

/// Writes a view the kernel accepted, with its `view_added` schema event.
pub(crate) fn save_view(
    connection: &Connection,
    view: &View,
    at: &str,
) -> Result<(), StorageError> {
    let definition = serde_json::to_string(view)?;
    connection.execute(
        "INSERT INTO views (name, definition) VALUES (?1, ?2)",
        params![view.key, definition],
    )?;
    log_schema_change(connection, View::ADDED, view, at)
}
