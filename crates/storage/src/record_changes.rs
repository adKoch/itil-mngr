//! Creating records, changing and listing them: the kernel decides, storage writes a record and its events together.

use kernel::{
    FieldEdit, NewRecord, Record, RecordEdit, RecordEvent, RecordType, Schema, TraitLibrary,
};
use rusqlite::Connection;

use crate::{
    Database, StorageError, builtin, definitions, event_log, numbering, record_id, record_table,
};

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
            let (library, record_type) = load_type(connection, type_key)?;
            let number = numbering::take_next(connection, type_key)?;
            let new = NewRecord {
                id: record_id::generate(),
                number,
                ..draft
            };
            let record = schema_of(connection, &record_type, &library)?.create(new, at)?;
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
            let (schema, mut record) = load_record(connection, key_or_id)?;
            let events = schema.change_record(&record, edits, at)?;
            save(connection, &mut record, &events)?;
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
            let (schema, mut record) = load_record(connection, key_or_id)?;
            let event = schema.move_to(&record, state, at)?;
            save(connection, &mut record, std::slice::from_ref(&event))?;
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

fn load_record(connection: &Connection, key_or_id: &str) -> Result<(Schema, Record), StorageError> {
    let record = record_table::require(connection, key_or_id)?;
    let (library, record_type) = load_type(connection, &record.type_key)?;
    Ok((schema_of(connection, &record_type, &library)?, record))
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
) -> Result<(TraitLibrary, RecordType), StorageError> {
    let library = definitions::load_library(connection)?;
    let catalog = definitions::load_catalog(connection, &library)?;
    let record_type = catalog
        .get(type_key)
        .cloned()
        .ok_or_else(|| StorageError::UnknownType(type_key.to_owned()))?;
    Ok((library, record_type))
}

/// Writes the events and the record as they leave it, in the caller's transaction.
fn save(
    connection: &Connection,
    record: &mut Record,
    events: &[RecordEvent],
) -> Result<(), StorageError> {
    for event in events {
        record.apply(event);
        event_log::append_for_record(connection, &record.id, event)?;
    }
    record_table::update(connection, record)
}
