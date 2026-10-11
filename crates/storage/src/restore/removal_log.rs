//! Reading a trait removal back from the event log: its `trait_removed` entry and the `field_cleared`
//! events logged just before it, in the same transaction (`../removal.rs`).

use kernel::{Record, RecordEvent, TraitError, TraitRemoval};
use rusqlite::Connection;

use crate::{StorageError, record_table};

/// A record and the events by which one removal cleared its values.
pub(super) struct ClearedRecord {
    pub(super) record: Record,
    pub(super) events: Vec<RecordEvent>,
}

/// Where a removal sits in the log: its event's id.
pub(super) type LogPosition = i64;

/// The most recent removal of the trait; refused when the log holds none.
pub(super) fn last_removal(
    connection: &Connection,
    key: &str,
) -> Result<(LogPosition, TraitRemoval), StorageError> {
    let mut statement = connection.prepare(
        "SELECT id, payload FROM events WHERE record_id IS NULL AND kind = 'trait_removed' \
         ORDER BY id DESC",
    )?;
    let mut rows = statement.query([])?;
    while let Some(row) = rows.next()? {
        let removal: TraitRemoval = serde_json::from_str(&row.get::<_, String>(1)?)?;
        if removal.trait_key() == key {
            return Ok((row.get(0)?, removal));
        }
    }
    Err(never_removed(key))
}

fn never_removed(key: &str) -> StorageError {
    TraitError::NeverRemoved {
        key: key.to_owned(),
    }
    .into()
}

/// The records the removal at `position` cleared values from, each with its events, oldest first.
pub(super) fn records_cleared_by(
    connection: &Connection,
    position: LogPosition,
    key: &str,
) -> Result<Vec<ClearedRecord>, StorageError> {
    let mut cleared: Vec<ClearedRecord> = Vec::new();
    for event in clearing_events(connection, position, key)? {
        match cleared.iter_mut().find(|each| clears(&event, &each.record)) {
            Some(known) => known.events.push(event),
            None => cleared.extend(cleared_record(connection, event)?),
        }
    }
    Ok(cleared)
}

fn clears(event: &RecordEvent, record: &Record) -> bool {
    matches!(event, RecordEvent::FieldCleared { id, .. } if *id == record.id)
}

fn cleared_record(
    connection: &Connection,
    event: RecordEvent,
) -> Result<Option<ClearedRecord>, StorageError> {
    let RecordEvent::FieldCleared { id, .. } = &event else {
        return Ok(None);
    };
    let record = record_table::find(connection, id)?;
    Ok(record.map(|record| ClearedRecord {
        record,
        events: vec![event],
    }))
}

/// The `field_cleared` events of the trait right before `position`: the removal logs them, then its
/// own entry, in one transaction, so the run of them ending there is exactly the removal's.
fn clearing_events(
    connection: &Connection,
    position: LogPosition,
    key: &str,
) -> Result<Vec<RecordEvent>, StorageError> {
    let mut statement =
        connection.prepare("SELECT kind, payload FROM events WHERE id < ?1 ORDER BY id DESC")?;
    let mut rows = statement.query([position])?;
    let mut events = Vec::new();
    while let Some(row) = rows.next()? {
        if row.get::<_, String>(0)? != "field_cleared" {
            break;
        }
        let event: RecordEvent = serde_json::from_str(&row.get::<_, String>(1)?)?;
        if !clears_for(&event, key) {
            break;
        }
        events.push(event);
    }
    events.reverse();
    Ok(events)
}

fn clears_for(event: &RecordEvent, key: &str) -> bool {
    matches!(event, RecordEvent::FieldCleared { trait_key, .. } if trait_key == key)
}
