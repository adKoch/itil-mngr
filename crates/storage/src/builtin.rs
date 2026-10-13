//! The built-in traits' modes and the names their values may take (REQ-002 §2.1): storage keeps them, the kernel
//! decides (ADR-006).

use kernel::{
    BuiltinError, BuiltinMode, BuiltinModeChanged, BuiltinModes, BuiltinRules, BuiltinTrait,
    KnownNames,
};
use rusqlite::{Connection, TransactionBehavior};
use serde_json::{Map, Value};

use crate::schema_changes::log_schema_change;
use crate::{Database, StorageError};

/// Why a mode change was refused: the kernel does not allow that mode yet, or storage failed.
#[derive(Debug, thiserror::Error)]
pub enum BuiltinModeError {
    #[error("{0}")]
    Refused(#[from] BuiltinError),
    #[error(transparent)]
    Storage(#[from] StorageError),
}

impl Database {
    /// The mode of every built-in trait; a database made by 0.1 has them all off.
    pub fn builtin_modes(&self) -> Result<BuiltinModes, StorageError> {
        read_modes(&self.connection)
    }

    /// Gives the built-in trait the mode and logs a `builtin_mode_changed` schema event, in one immediate
    /// transaction. `None` when the trait has that mode already, so nothing is logged.
    pub fn set_builtin_mode(
        &mut self,
        builtin: BuiltinTrait,
        mode: BuiltinMode,
        at: &str,
    ) -> Result<Option<BuiltinModeChanged>, BuiltinModeError> {
        // Not `Database::write`: its body can only fail with a `StorageError`, which has no kernel refusal of a mode.
        let transaction = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(StorageError::from)?;
        let change = read_modes(&transaction)?.change_of(builtin, mode, at)?;
        if let Some(change) = &change {
            write_mode(&transaction, change)?;
            log_schema_change(&transaction, change.kind(), change, at)?;
        }
        transaction.commit().map_err(StorageError::from)?;
        Ok(change)
    }
}

/// The stored modes and known names, which the kernel checks every record change against.
pub(crate) fn rules(connection: &Connection) -> Result<BuiltinRules, StorageError> {
    Ok(BuiltinRules {
        modes: read_modes(connection)?,
        known: KnownNames {
            scopes: names_in(connection, "scopes")?,
            users: names_in(connection, "users")?,
            groups: names_in(connection, "groups")?,
        },
    })
}

/// Read through the kernel's type, so a row it does not know is refused (ADR-011).
fn read_modes(connection: &Connection) -> Result<BuiltinModes, StorageError> {
    let mut statement = connection.prepare("SELECT builtin, mode FROM builtin_modes")?;
    let rows = statement.query_map([], |row| {
        Ok((row.get::<_, String>(0)?, Value::String(row.get(1)?)))
    })?;
    let modes = rows.collect::<Result<Map<_, _>, _>>()?;
    Ok(serde_json::from_value(Value::Object(modes))?)
}

fn write_mode(connection: &Connection, change: &BuiltinModeChanged) -> Result<(), StorageError> {
    connection.execute(
        "UPDATE builtin_modes SET mode = ?2 WHERE builtin = ?1",
        [change.builtin.name(), change.to.name()],
    )?;
    Ok(())
}

/// The keys of a table of managed data, in the order added; `table` is one of this file's names, never input.
fn names_in(connection: &Connection, table: &str) -> Result<Vec<String>, StorageError> {
    let mut statement = connection.prepare(&format!("SELECT name FROM {table} ORDER BY rowid"))?;
    let names = statement.query_map([], |row| row.get(0))?;
    Ok(names.collect::<Result<_, _>>()?)
}
