//! The append-only event log (ADR-006). Record events carry the record's id; trait and type changes do not.

use kernel::RecordEvent;
use rusqlite::{Connection, params};
use serde::Serialize;

use crate::StorageError;

/// One line of the log, ready to append.
pub(crate) struct LogEntry {
    kind: &'static str,
    payload: String,
    at: String,
}

impl LogEntry {
    pub(crate) fn of_record_event(event: &RecordEvent) -> Result<Self, StorageError> {
        Self::new(event.kind(), event, event.at())
    }

    pub(crate) fn of_schema_change(
        kind: &'static str,
        payload: &impl Serialize,
        at: &str,
    ) -> Result<Self, StorageError> {
        Self::new(kind, payload, at)
    }

    fn new(kind: &'static str, payload: &impl Serialize, at: &str) -> Result<Self, StorageError> {
        Ok(LogEntry {
            kind,
            payload: serde_json::to_string(payload)?,
            at: at.to_owned(),
        })
    }
}

pub(crate) fn append_for_record(
    connection: &Connection,
    record_id: &str,
    event: &RecordEvent,
) -> Result<(), StorageError> {
    append(
        connection,
        Some(record_id),
        &LogEntry::of_record_event(event)?,
    )
}

pub(crate) fn append(
    connection: &Connection,
    record_id: Option<&str>,
    entry: &LogEntry,
) -> Result<(), StorageError> {
    connection.execute(
        "INSERT INTO events (record_id, kind, payload, happened_at) VALUES (?1, ?2, ?3, ?4)",
        params![record_id, entry.kind, entry.payload, entry.at],
    )?;
    Ok(())
}

/// The record's events, oldest first.
pub(crate) fn read_for_record(
    connection: &Connection,
    record_id: &str,
) -> Result<Vec<RecordEvent>, StorageError> {
    let mut statement =
        connection.prepare("SELECT payload FROM events WHERE record_id = ?1 ORDER BY id")?;
    let payloads = statement
        .query_map([record_id], |row| row.get::<_, String>(0))?
        .collect::<Result<Vec<_>, _>>()?;
    let events = payloads.iter().map(|payload| serde_json::from_str(payload));
    Ok(events.collect::<Result<_, _>>()?)
}
