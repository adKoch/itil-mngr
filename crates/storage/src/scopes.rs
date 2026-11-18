//! Scopes as data (REQ-002 §2.1): kept in the `scopes` table like traits, each one added a schema event. Their keys
//! are the known scopes a record change is checked against (`builtin::rules`).

use kernel::{Scope, ScopeError, Scopes};
use rusqlite::{Connection, TransactionBehavior, params};

use crate::schema_changes::log_schema_change;
use crate::{Database, StorageError};

/// Why scopes could not be added or read: the kernel refused one, or storage failed.
#[derive(Debug, thiserror::Error)]
pub enum ScopesError {
    #[error("{0}")]
    Refused(#[from] ScopeError),
    #[error(transparent)]
    Storage(#[from] StorageError),
}

impl From<rusqlite::Error> for ScopesError {
    fn from(error: rusqlite::Error) -> Self {
        ScopesError::Storage(error.into())
    }
}

impl Database {
    /// Every scope, in the order added; the kernel checks them again as they are read.
    pub fn scopes(&self) -> Result<Scopes, ScopesError> {
        read_scopes(&self.connection)
    }

    /// Adds the scope and logs it as a `scope_added` schema event, in one immediate transaction.
    pub fn add_scope(&mut self, scope: Scope, at: &str) -> Result<Scope, ScopesError> {
        // Not `Database::write`: its body can only fail with a `StorageError`, which has no kernel refusal of a scope.
        let transaction = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let mut scopes = read_scopes(&transaction)?;
        let added = scopes.add(scope)?.clone();
        insert(&transaction, &added)?;
        log_schema_change(&transaction, Scope::ADDED, &added, at)?;
        transaction.commit()?;
        Ok(added)
    }
}

/// Rebuilds the scopes by adding the stored ones again; stored JSON with an unknown key is refused (ADR-011).
fn read_scopes(connection: &Connection) -> Result<Scopes, ScopesError> {
    let mut statement = connection.prepare("SELECT definition FROM scopes ORDER BY rowid")?;
    let texts = statement
        .query_map([], |row| row.get::<_, String>(0))?
        .collect::<Result<Vec<_>, _>>()?;
    let mut scopes = Scopes::new();
    for text in texts {
        let stored: Scope = serde_json::from_str(&text).map_err(StorageError::from)?;
        scopes.add(stored)?;
    }
    Ok(scopes)
}

fn insert(connection: &Connection, scope: &Scope) -> Result<(), StorageError> {
    let definition = serde_json::to_string(scope)?;
    connection.execute(
        "INSERT INTO scopes (name, definition) VALUES (?1, ?2)",
        params![scope.key, definition],
    )?;
    Ok(())
}
