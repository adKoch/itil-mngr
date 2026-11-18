//! The built-in traits' modes and the names their values may take (REQ-002 §2.1): storage keeps them, the kernel
//! decides (ADR-006).

mod assignment_move;

use kernel::{
    AssignmentMoveRefused, BuiltinError, BuiltinMode, BuiltinModeChanged, BuiltinModes,
    BuiltinRules, BuiltinTrait, KnownNames,
};
use rusqlite::{Connection, TransactionBehavior};
use serde_json::{Map, Value};

use crate::schema_changes::log_schema_change;
use crate::{Database, StorageError};

/// Why a mode change was refused: the kernel does not allow that mode yet, it refuses a value of the old
/// `assignment` trait as a built-in value, or storage failed.
#[derive(Debug, thiserror::Error)]
pub enum BuiltinModeError {
    #[error("{0}")]
    Refused(#[from] BuiltinError),
    #[error("{0}")]
    MoveRefused(#[from] AssignmentMoveRefused),
    #[error(transparent)]
    Storage(#[from] StorageError),
}

impl Database {
    /// The mode of every built-in trait; a database made by 0.1 has them all off.
    pub fn builtin_modes(&self) -> Result<BuiltinModes, StorageError> {
        read_modes(&self.connection)
    }

    /// Gives the built-in trait the mode and logs a `builtin_mode_changed` schema event, in one immediate
    /// transaction. `None` when the trait has that mode already, so nothing is logged. Turning assignment on or
    /// enforced in a database made by 0.1 also moves the values of its old `assignment` trait to the built-in
    /// values and removes the trait, in the same transaction (`assignment_move.rs`).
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
            save_change(&transaction, change, at)?;
        }
        transaction.commit().map_err(StorageError::from)?;
        Ok(change)
    }
}

/// The mode first, so the moved values are checked against it.
fn save_change(
    connection: &Connection,
    change: &BuiltinModeChanged,
    at: &str,
) -> Result<(), BuiltinModeError> {
    write_mode(connection, change)?;
    log_schema_change(connection, change.kind(), change, at)?;
    if change.builtin == BuiltinTrait::Assignment && !change.to.is_off() {
        assignment_move::move_old_assignment(connection, at)?;
    }
    Ok(())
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
