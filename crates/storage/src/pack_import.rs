//! Importing a file of traits and types: all of it or nothing, every conflict named (REQ-001 §2.7).

use kernel::{RecordType, Trait};
use rusqlite::{Connection, TransactionBehavior};

use crate::definitions::{self, Definitions, Table};
use crate::schema_changes::{accepted_trait, log_schema_change};
use crate::{Database, Pack, StorageError};

/// What an import added, and what it found already there unchanged.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Imported {
    pub added: PackKeys,
    pub unchanged: PackKeys,
}

/// Keys of traits and types, in the order the file gives them.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PackKeys {
    pub traits: Vec<String>,
    pub types: Vec<String>,
}

/// A trait or type of the file that cannot be imported, and why.
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
#[error("{kind} \"{key}\": {problem}")]
pub struct ImportConflict {
    pub kind: &'static str,
    pub key: String,
    pub problem: String,
}

/// Why an import was refused: every conflict in the file, or a storage failure.
#[derive(Debug, thiserror::Error)]
pub enum ImportError {
    #[error("the import is refused; nothing changed")]
    Conflicts(Vec<ImportConflict>),
    #[error(transparent)]
    Storage(#[from] StorageError),
}

impl Database {
    /// Imports traits, keeping their origin, then types, in one immediate transaction. One identical to
    /// what is stored is skipped as unchanged; any conflict refuses the whole file, naming each one.
    pub fn import_pack(&mut self, pack: &Pack, at: &str) -> Result<Imported, ImportError> {
        // Not `Database::write`: its body can only fail with a `StorageError`, which cannot list conflicts.
        let transaction = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(StorageError::from)?;
        let mut import = Import::new(definitions::load_definitions(&transaction)?);
        import.check(pack);
        if !import.conflicts.is_empty() {
            return Err(ImportError::Conflicts(import.conflicts));
        }
        import.save(&transaction, at)?;
        transaction.commit().map_err(StorageError::from)?;
        Ok(import.outcome)
    }
}

/// The stored library and catalog, with the file's new items added in memory before anything is written.
struct Import {
    loaded: Definitions,
    outcome: Imported,
    conflicts: Vec<ImportConflict>,
}

enum Found {
    Added,
    Unchanged,
}

#[derive(Clone, Copy)]
enum Kind {
    Trait,
    Type,
}

impl Import {
    fn new(loaded: Definitions) -> Self {
        let outcome = Imported::default();
        Self {
            loaded,
            outcome,
            conflicts: Vec::new(),
        }
    }

    fn check(&mut self, pack: &Pack) {
        for new_trait in &pack.traits {
            let found = self.check_trait(new_trait);
            self.note(Kind::Trait, &new_trait.key, found);
        }
        for record_type in &pack.types {
            let found = self.check_type(record_type);
            self.note(Kind::Type, &record_type.key, found);
        }
    }

    fn check_trait(&mut self, new_trait: &Trait) -> Result<Found, String> {
        let key = &new_trait.key;
        let Some(stored) = self.loaded.library.get(key) else {
            self.loaded
                .catalog
                .check_trait_fields(&new_trait.fields)
                .map_err(problem)?;
            let library = &mut self.loaded.library;
            definitions::add_to_library(library, new_trait.clone()).map_err(problem)?;
            return Ok(Found::Added);
        };
        compare(stored == new_trait, self.outcome.added.traits.contains(key))
    }

    fn check_type(&mut self, record_type: &RecordType) -> Result<Found, String> {
        let key = &record_type.key;
        let Some(stored) = self.loaded.catalog.get(key) else {
            let catalog = &mut self.loaded.catalog;
            catalog
                .add(record_type.clone(), &self.loaded.library)
                .map_err(problem)?;
            return Ok(Found::Added);
        };
        compare(
            stored == record_type,
            self.outcome.added.types.contains(key),
        )
    }

    fn note(&mut self, kind: Kind, key: &str, found: Result<Found, String>) {
        let keys = match found {
            Ok(Found::Added) => &mut self.outcome.added,
            Ok(Found::Unchanged) => &mut self.outcome.unchanged,
            Err(problem) => return self.conflicts.push(kind.conflict(key, problem)),
        };
        kind.keys_in(keys).push(key.to_owned());
    }

    fn save(&self, connection: &Connection, at: &str) -> Result<(), StorageError> {
        for key in &self.outcome.added.traits {
            let accepted = accepted_trait(&self.loaded.library, key)?;
            definitions::insert(connection, Table::Traits, accepted)?;
            log_schema_change(connection, "trait_added", accepted, at)?;
        }
        for key in &self.outcome.added.types {
            let accepted = self.loaded.catalog.get(key);
            let accepted = accepted.ok_or_else(|| StorageError::UnknownType(key.clone()))?;
            definitions::insert(connection, Table::Types, accepted)?;
            log_schema_change(connection, "type_added", accepted, at)?;
        }
        Ok(())
    }
}

/// A key already present: identical is fine once; the same key twice in the file is a conflict.
fn compare(identical: bool, added_by_this_file: bool) -> Result<Found, String> {
    match (identical, added_by_this_file) {
        (_, true) => Err("the file holds it twice".to_owned()),
        (true, false) => Ok(Found::Unchanged),
        (false, false) => Err("the key is in use with a different content".to_owned()),
    }
}

fn problem(refusal: impl std::fmt::Display) -> String {
    refusal.to_string()
}

impl Kind {
    fn keys_in(self, keys: &mut PackKeys) -> &mut Vec<String> {
        match self {
            Kind::Trait => &mut keys.traits,
            Kind::Type => &mut keys.types,
        }
    }

    fn conflict(self, key: &str, problem: String) -> ImportConflict {
        let kind = match self {
            Kind::Trait => "trait",
            Kind::Type => "type",
        };
        ImportConflict {
            kind,
            key: key.to_owned(),
            problem,
        }
    }
}
