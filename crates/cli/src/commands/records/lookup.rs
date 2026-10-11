//! What every record command needs from storage: finding a type and the fields its records have.

use kernel::{FieldDefinition, RecordType};
use storage::{Database, StorageError};

use crate::failure::Failure;

pub fn record_type(database: &Database, type_key: &str) -> Result<RecordType, Failure> {
    let catalog = database.type_catalog()?;
    let found = catalog.get(type_key).cloned();
    Ok(found.ok_or_else(|| StorageError::UnknownType(type_key.to_owned()))?)
}

pub fn fields_of(database: &Database, type_key: &str) -> Result<Vec<FieldDefinition>, Failure> {
    let record_type = record_type(database, type_key)?;
    let library = database.trait_library()?;
    record_type
        .fields(&library)
        .map_err(|error| Failure::rejected(error.to_string(), Vec::new()))
}
