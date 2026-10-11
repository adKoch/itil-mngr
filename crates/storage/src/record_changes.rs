//! Creating records and changing them: the kernel decides, storage writes the record and its event together.

use kernel::{
    FieldEdit, NewRecord, Record, RecordError, RecordEvent, RecordType, Schema, TraitLibrary,
};
use rusqlite::Connection;

use crate::{Database, StorageError, definitions, event_log, numbering, record_id, record_table};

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
            let record = Schema::new(&record_type, &library)?.create(new, at)?;
            record_table::insert(connection, &record)?;
            event_log::append_for_record(connection, &record.id, &record.creation_event())?;
            Ok(record)
        })
    }

    pub fn change_field(
        &mut self,
        key_or_id: &str,
        edit: FieldEdit,
        at: &str,
    ) -> Result<RecordEvent, StorageError> {
        self.change_record(key_or_id, |schema, record| {
            schema.change_field(record, edit, at)
        })
    }

    pub fn move_record(
        &mut self,
        key_or_id: &str,
        state: &str,
        at: &str,
    ) -> Result<RecordEvent, StorageError> {
        self.change_record(key_or_id, |schema, record| {
            schema.move_to(record, state, at)
        })
    }

    /// The record with this key or id.
    pub fn record(&self, key_or_id: &str) -> Result<Record, StorageError> {
        record_table::require(&self.connection, key_or_id)
    }

    /// The events of the record with this key or id, oldest first; each carries its time.
    pub fn events_of(&self, key_or_id: &str) -> Result<Vec<RecordEvent>, StorageError> {
        let record = self.record(key_or_id)?;
        event_log::read_for_record(&self.connection, &record.id)
    }

    fn change_record(
        &mut self,
        key_or_id: &str,
        decide: impl FnOnce(&Schema, &Record) -> Result<RecordEvent, RecordError>,
    ) -> Result<RecordEvent, StorageError> {
        self.write(|connection| {
            let mut record = record_table::require(connection, key_or_id)?;
            let (library, record_type) = load_type(connection, &record.type_key)?;
            let event = decide(&Schema::new(&record_type, &library)?, &record)?;
            record.apply(&event);
            record_table::update(connection, &record)?;
            event_log::append_for_record(connection, &record.id, &event)?;
            Ok(event)
        })
    }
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
