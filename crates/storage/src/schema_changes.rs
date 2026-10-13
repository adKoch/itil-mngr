//! Saving traits and types: the kernel checks the change, storage keeps the result and logs it (ADR-006).

use kernel::{RecordType, Trait, TraitEdit, TraitLibrary, TypeCatalog};
use rusqlite::Connection;

use crate::definitions::{self, Table};
use crate::event_log::{self, LogEntry};
use crate::{Database, StorageError};

impl Database {
    /// Every trait in the library, in the order added; the kernel re-checks them as they are read.
    pub fn trait_library(&self) -> Result<TraitLibrary, StorageError> {
        definitions::load_library(&self.connection)
    }

    pub fn type_catalog(&self) -> Result<TypeCatalog, StorageError> {
        let library = self.trait_library()?;
        definitions::load_catalog(&self.connection, &library)
    }

    /// Adds a trait; its `origin` says whether it is a base or a custom one.
    pub fn add_trait(&mut self, new_trait: Trait, at: &str) -> Result<(), StorageError> {
        self.write(|connection| {
            let mut library = definitions::load_library(connection)?;
            let catalog = definitions::load_catalog(connection, &library)?;
            let key = new_trait.key.clone();
            definitions::add_to_library(&mut library, new_trait)?;
            let accepted = accepted_trait(&library, &key)?;
            catalog.check_trait_fields(&accepted.fields)?;
            definitions::insert(connection, Table::Traits, accepted)?;
            log_schema_change(connection, "trait_added", accepted, at)
        })
    }

    pub fn edit_trait(&mut self, key: &str, edit: TraitEdit, at: &str) -> Result<(), StorageError> {
        self.write(|connection| {
            let mut library = definitions::load_library(connection)?;
            let catalog = definitions::load_catalog(connection, &library)?;
            library.edit(key, edit)?;
            let edited = accepted_trait(&library, key)?;
            catalog.check_trait_fields(&edited.fields)?;
            definitions::replace(connection, Table::Traits, edited)?;
            log_schema_change(connection, "trait_edited", edited, at)
        })
    }

    pub fn add_type(&mut self, record_type: RecordType, at: &str) -> Result<(), StorageError> {
        self.write(|connection| {
            let library = definitions::load_library(connection)?;
            let mut catalog = definitions::load_catalog(connection, &library)?;
            catalog.add(record_type.clone(), &library)?;
            definitions::insert(connection, Table::Types, &record_type)?;
            log_schema_change(connection, "type_added", &record_type, at)
        })
    }

    /// Adds a library trait to a stored type, pack types included, and logs the edited type as a
    /// `type_edited` schema change. Records are left as they are (REQ-002 §2.8).
    pub fn add_trait_to_type(
        &mut self,
        type_key: &str,
        trait_key: &str,
        at: &str,
    ) -> Result<RecordType, StorageError> {
        self.write(|connection| {
            let library = definitions::load_library(connection)?;
            let mut catalog = definitions::load_catalog(connection, &library)?;
            let edited = catalog.add_trait_to_type(type_key, trait_key, &library)?;
            definitions::replace(connection, Table::Types, edited)?;
            log_schema_change(connection, "type_edited", edited, at)?;
            Ok(edited.clone())
        })
    }
}

pub(crate) fn accepted_trait<'a>(
    library: &'a TraitLibrary,
    key: &str,
) -> Result<&'a Trait, StorageError> {
    // The kernel just accepted it, so it is there.
    library.get(key).ok_or_else(|| {
        kernel::TraitError::UnknownTrait {
            key: key.to_owned(),
        }
        .into()
    })
}

pub(crate) fn log_schema_change(
    connection: &Connection,
    kind: &'static str,
    payload: &impl serde::Serialize,
    at: &str,
) -> Result<(), StorageError> {
    let entry = LogEntry::of_schema_change(kind, payload, at)?;
    event_log::append(connection, None, &entry)
}
