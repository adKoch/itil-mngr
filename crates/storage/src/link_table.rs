//! The `links` table: every relation between two records, by their ids (ADR-010).

use std::str::FromStr;

use kernel::{Link, RelationKind};
use rusqlite::{Connection, Row, params};

use crate::StorageError;

pub(crate) fn insert(connection: &Connection, link: &Link, at: &str) -> Result<(), StorageError> {
    connection.execute(
        "INSERT INTO links (source_id, kind, target_id, created_at) VALUES (?1, ?2, ?3, ?4)",
        params![link.source, link.kind.name(), link.target, at],
    )?;
    Ok(())
}

pub(crate) fn delete(connection: &Connection, link: &Link) -> Result<(), StorageError> {
    connection.execute(
        "DELETE FROM links WHERE source_id = ?1 AND kind = ?2 AND target_id = ?3",
        params![link.source, link.kind.name(), link.target],
    )?;
    Ok(())
}

/// The links that start at the record, in the order they were added.
pub(crate) fn outgoing(
    connection: &Connection,
    record_id: &str,
) -> Result<Vec<Link>, StorageError> {
    select(connection, "source_id", record_id)
}

/// The links that end at the record, in the order they were added.
pub(crate) fn incoming(
    connection: &Connection,
    record_id: &str,
) -> Result<Vec<Link>, StorageError> {
    select(connection, "target_id", record_id)
}

fn select(
    connection: &Connection,
    column: &str,
    record_id: &str,
) -> Result<Vec<Link>, StorageError> {
    let sql =
        format!("SELECT source_id, kind, target_id FROM links WHERE {column} = ?1 ORDER BY rowid");
    let mut statement = connection.prepare(&sql)?;
    let stored = statement
        .query_map([record_id], read_row)?
        .collect::<Result<Vec<_>, _>>()?;
    stored.into_iter().map(StoredLink::into_link).collect()
}

/// A row whose kind is not yet checked against the kernel's kinds.
struct StoredLink {
    source: String,
    kind: String,
    target: String,
}

impl StoredLink {
    /// A kind the kernel does not know is refused when read, like any stored definition (ADR-011).
    fn into_link(self) -> Result<Link, StorageError> {
        let kind = RelationKind::from_str(&self.kind)?;
        Ok(Link::new(&self.source, kind, &self.target))
    }
}

fn read_row(row: &Row) -> rusqlite::Result<StoredLink> {
    Ok(StoredLink {
        source: row.get(0)?,
        kind: row.get(1)?,
        target: row.get(2)?,
    })
}
