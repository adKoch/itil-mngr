//! Reading a trait removal back from the event log: its `trait_removed` entry and the `field_cleared`
//! events logged just before it, in the same transaction (`../removal.rs`).

use std::collections::HashMap;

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

/// The `field_cleared` events of one record id, before the record is read.
struct ClearedEvents {
    record_id: String,
    events: Vec<RecordEvent>,
}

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

/// The records the removal at `position` cleared values from, each with its events, in the order the
/// removal cleared them; a record no longer stored is left out.
pub(super) fn records_cleared_by(
    connection: &Connection,
    position: LogPosition,
    removal: &TraitRemoval,
) -> Result<Vec<ClearedRecord>, StorageError> {
    let events = clearing_events(connection, position, removal.trait_key())?;
    let mut records = records_by_id(connection, &removal.plan.types)?;
    let with_record = |group: ClearedEvents| {
        let record = records.remove(&group.record_id)?;
        let events = group.events;
        Some(ClearedRecord { record, events })
    };
    Ok(grouped_by_record(events)
        .into_iter()
        .filter_map(with_record)
        .collect())
}

/// The run of the trait's `field_cleared` events right before `position`, oldest first: the removal
/// logs them, then its own entry, in one transaction, so the run ending there is exactly the removal's.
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

/// The records of the types the removal cleared, by id: one query per type rather than one per record.
/// Only their values come back (`TraitRemoval::restoring_events`), and a record keeps its type.
fn records_by_id(
    connection: &Connection,
    type_keys: &[String],
) -> Result<HashMap<String, Record>, StorageError> {
    let mut records = HashMap::new();
    for type_key in type_keys {
        let of_type = record_table::of_type(connection, type_key)?;
        records.extend(
            of_type
                .into_iter()
                .map(|record| (record.id.clone(), record)),
        );
    }
    Ok(records)
}

/// The events per record id, in the order each id first appears; a map from id to its group keeps this
/// linear in the number of events, however many records the removal cleared.
fn grouped_by_record(events: Vec<RecordEvent>) -> Vec<ClearedEvents> {
    let mut groups: Vec<ClearedEvents> = Vec::new();
    let mut group_of_id: HashMap<String, usize> = HashMap::new();
    for event in events {
        let RecordEvent::FieldCleared { id, .. } = &event else {
            continue;
        };
        let group = *group_of_id.entry(id.clone()).or_insert_with(|| {
            let record_id = id.clone();
            let events = Vec::new();
            groups.push(ClearedEvents { record_id, events });
            groups.len() - 1
        });
        groups[group].events.push(event);
    }
    groups
}
