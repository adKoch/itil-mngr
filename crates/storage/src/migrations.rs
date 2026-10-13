use rusqlite::{Connection, Transaction, TransactionBehavior};

use crate::{StorageError, record_id};

/// Numbered SQL, applied in order; the schema version is SQLite's `user_version` (ADR-009).
const MIGRATIONS: &[&str] = &[
    include_str!("migrations/0001_initial.sql"),
    include_str!("migrations/0002_text_record_ids.sql"),
    include_str!("migrations/0003_opaque_record_ids.sql"),
    include_str!("migrations/0004_links.sql"),
    include_str!("migrations/0005_builtin_traits.sql"),
];

/// The schema version a fully migrated database has.
pub const LATEST_VERSION: usize = MIGRATIONS.len();

/// Applies the migrations the database lacks. The version is read inside a write transaction so that
/// two processes opening the same new file apply each migration once.
pub(crate) fn migrate(connection: &mut Connection) -> Result<(), StorageError> {
    migrate_with(connection, MIGRATIONS)
}

fn migrate_with(connection: &mut Connection, scripts: &[&str]) -> Result<(), StorageError> {
    record_id::register_for_migrations(connection)?;
    let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let current = schema_version(&transaction)?;
    if current > scripts.len() {
        return Err(StorageError::SchemaTooNew {
            found: current,
            known: scripts.len(),
        });
    }
    apply_from(&transaction, scripts, current)?;
    transaction.commit()?;
    Ok(())
}

pub(crate) fn schema_version(connection: &Connection) -> Result<usize, StorageError> {
    let version: i64 = connection.query_row("PRAGMA user_version", [], |row| row.get(0))?;
    usize::try_from(version).map_err(|_| StorageError::InvalidSchemaVersion(version))
}

fn apply_from(
    transaction: &Transaction,
    scripts: &[&str],
    current: usize,
) -> Result<(), StorageError> {
    for (index, script) in scripts.iter().enumerate().skip(current) {
        transaction.execute_batch(script)?;
        transaction.pragma_update(None, "user_version", index + 1)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests;
