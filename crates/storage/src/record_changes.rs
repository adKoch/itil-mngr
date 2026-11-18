//! Creating records, changing and listing them: the kernel decides, storage writes a record and its events together.

use kernel::{
    FieldEdit, NewRecord, Record, RecordEdit, RecordEvent, RecordType, Schema, TraitLibrary,
};
use rusqlite::Connection;

use crate::definitions::{self, Definitions};
use crate::exclusive::Rules;
use crate::{Database, StorageError, builtin, event_log, numbering, record_id, record_table};

impl Database {
    /// Creates a record of the type. Its number comes from the type's counter, its key follows from the number
    /// (`CHG-12`, ADR-004) and its id is a new UUID (ADR-010); a refused record leaves neither a number taken
    /// nor anything written.
    pub fn create_record(
        &mut self,
        type_key: &str,
        draft: NewRecord,
        at: &str,
    ) -> Result<Record, StorageError> {
        self.write(|connection| {
            let (definitions, record_type) = load_type(connection, type_key)?;
            let new = numbered(connection, type_key, draft)?;
            let schema = schema_of(connection, &record_type, &definitions.library)?;
            let record = schema.create(new, at)?;
            rules_of(&definitions).check(connection, None, &record)?;
            record_table::insert(connection, &record)?;
            event_log::append_for_record(connection, &record.id, &record.creation_event())?;
            Ok(record)
        })
    }

    /// Applies the edits (title, description, tags, fields and built-in values) as one change: the kernel checks
    /// the record they leave behind once, and the record with one event per edit that changed it is saved in one
    /// transaction, or nothing is (ADR-006).
    pub fn change_record(
        &mut self,
        key_or_id: &str,
        edits: Vec<RecordEdit>,
        at: &str,
    ) -> Result<Vec<RecordEvent>, StorageError> {
        self.write(|connection| {
            let editing = load_record(connection, key_or_id)?;
            let events = editing.schema.change_record(&editing.record, edits, at)?;
            editing.save(connection, &events)?;
            Ok(events)
        })
    }

    /// Field edits only, saved like `change_record`.
    pub fn change_fields(
        &mut self,
        key_or_id: &str,
        edits: Vec<FieldEdit>,
        at: &str,
    ) -> Result<Vec<RecordEvent>, StorageError> {
        let edits = edits.into_iter().map(RecordEdit::Field).collect();
        self.change_record(key_or_id, edits, at)
    }

    /// One edit; `None` when it leaves the value as it is, so nothing was logged.
    pub fn change_field(
        &mut self,
        key_or_id: &str,
        edit: FieldEdit,
        at: &str,
    ) -> Result<Option<RecordEvent>, StorageError> {
        let events = self.change_fields(key_or_id, vec![edit], at)?;
        Ok(events.into_iter().next())
    }

    pub fn move_record(
        &mut self,
        key_or_id: &str,
        state: &str,
        at: &str,
    ) -> Result<RecordEvent, StorageError> {
        self.write(|connection| {
            let editing = load_record(connection, key_or_id)?;
            let event = editing.schema.move_to(&editing.record, state, at)?;
            editing.save(connection, std::slice::from_ref(&event))?;
            Ok(event)
        })
    }

    /// The record with this key or id.
    pub fn record(&self, key_or_id: &str) -> Result<Record, StorageError> {
        record_table::require(&self.connection, key_or_id)
    }

    /// The records of the type in key order; an unknown type is refused naming it.
    pub fn records_of_type(&self, type_key: &str) -> Result<Vec<Record>, StorageError> {
        load_type(&self.connection, type_key)?;
        record_table::of_type(&self.connection, type_key)
    }

    /// Every record in key order: by prefix, then by number.
    pub fn all_records(&self) -> Result<Vec<Record>, StorageError> {
        record_table::all(&self.connection)
    }

    /// The events of the record with this key or id, oldest first; each carries its time.
    pub fn events_of(&self, key_or_id: &str) -> Result<Vec<RecordEvent>, StorageError> {
        let record = self.record(key_or_id)?;
        event_log::read_for_record(&self.connection, &record.id)
    }
}

/// The draft with the type's next number and a new id.
fn numbered(
    connection: &Connection,
    type_key: &str,
    draft: NewRecord,
) -> Result<NewRecord, StorageError> {
    let number = numbering::take_next(connection, type_key)?;
    Ok(NewRecord {
        id: record_id::generate(),
        number,
        ..draft
    })
}

/// A stored record about to change, with what the change is checked against.
struct Editing {
    definitions: Definitions,
    schema: Schema,
    record: Record,
}

impl Editing {
    /// Writes the events and the record as they leave it, in the caller's transaction, once the record's window
    /// is checked against the open records (`exclusive.rs`).
    fn save(self, connection: &Connection, events: &[RecordEvent]) -> Result<(), StorageError> {
        let mut changed = self.record.clone();
        for event in events {
            changed.apply(event);
        }
        rules_of(&self.definitions).check(connection, Some(&self.record), &changed)?;
        for event in events {
            event_log::append_for_record(connection, &changed.id, event)?;
        }
        record_table::update(connection, &changed)
    }
}

fn load_record(connection: &Connection, key_or_id: &str) -> Result<Editing, StorageError> {
    let record = record_table::require(connection, key_or_id)?;
    let (definitions, record_type) = load_type(connection, &record.type_key)?;
    let schema = schema_of(connection, &record_type, &definitions.library)?;
    Ok(Editing {
        definitions,
        schema,
        record,
    })
}

/// The type's schema with the stored built-in modes and known names, so the kernel refuses what they do not allow.
fn schema_of(
    connection: &Connection,
    record_type: &RecordType,
    library: &TraitLibrary,
) -> Result<Schema, StorageError> {
    let rules = builtin::rules(connection)?;
    Ok(Schema::new(record_type, library)?.with_builtin_rules(rules))
}

fn load_type(
    connection: &Connection,
    type_key: &str,
) -> Result<(Definitions, RecordType), StorageError> {
    let definitions = definitions::load_definitions(connection)?;
    let record_type = definitions
        .catalog
        .get(type_key)
        .cloned()
        .ok_or_else(|| StorageError::UnknownType(type_key.to_owned()))?;
    Ok((definitions, record_type))
}

/// The exclusive-window rules of the definitions this write was checked with (REQ-003 §2.1).
fn rules_of(definitions: &Definitions) -> Rules<'_> {
    Rules {
        library: &definitions.library,
        catalog: &definitions.catalog,
    }
}
