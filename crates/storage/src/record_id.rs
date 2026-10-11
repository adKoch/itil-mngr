//! Opaque record ids (ADR-010): generated here in the adapter, never in the kernel.

use rusqlite::Connection;
use rusqlite::functions::FunctionFlags;
use uuid::Uuid;

/// A new UUID version 7: unique, and sortable by creation time.
pub(crate) fn generate() -> String {
    Uuid::now_v7().to_string()
}

/// Gives migrations the SQL function `new_record_id()`, so they can add ids to records that exist.
pub(crate) fn register_for_migrations(connection: &Connection) -> rusqlite::Result<()> {
    connection.create_scalar_function("new_record_id", 0, FunctionFlags::SQLITE_UTF8, |_| {
        Ok(generate())
    })
}
