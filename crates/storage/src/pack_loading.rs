//! Loading a pack: base traits and the types built on them, all kept or none (REQ-001 §2.7).

use kernel::{RecordType, Trait, TraitError, TypeError};
use rusqlite::{Connection, TransactionBehavior};

use crate::definitions::{self, Definitions, Table};
use crate::schema_changes::{accepted_trait, log_schema_change};
use crate::{Database, StorageError};

/// Base traits and the types that use them, loaded into a database in one step.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Pack {
    pub traits: Vec<Trait>,
    pub types: Vec<RecordType>,
}

/// Why a pack was refused: the trait or type the kernel refused, named, or a storage failure.
#[derive(Debug, thiserror::Error)]
pub enum PackError {
    #[error("the pack's trait \"{key}\" is refused: {source}")]
    Trait { key: String, source: TraitError },
    #[error("the pack's type \"{key}\" is refused: {source}")]
    Type { key: String, source: TypeError },
    #[error(transparent)]
    Storage(#[from] StorageError),
}

impl Database {
    /// Adds the pack's traits as base traits, then its types, each with its event, in one immediate
    /// transaction. The first trait or type the kernel refuses is named and nothing of the pack is kept.
    pub fn load_pack(&mut self, pack: &Pack, at: &str) -> Result<(), PackError> {
        // Not `Database::write`: its body can only fail with a `StorageError`, which cannot name the item.
        let transaction = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(StorageError::from)?;
        let mut loaded = definitions::load_definitions(&transaction)?;
        add_traits(&transaction, &mut loaded, &pack.traits, at)?;
        add_types(&transaction, &mut loaded, &pack.types, at)?;
        transaction.commit().map_err(StorageError::from)?;
        Ok(())
    }
}

fn add_traits(
    connection: &Connection,
    loaded: &mut Definitions,
    traits: &[Trait],
    at: &str,
) -> Result<(), PackError> {
    for new_trait in traits {
        accept_base_trait(loaded, new_trait).map_err(|source| PackError::Trait {
            key: new_trait.key.clone(),
            source,
        })?;
        let accepted = accepted_trait(&loaded.library, &new_trait.key)?;
        definitions::insert(connection, Table::Traits, accepted)?;
        log_schema_change(connection, "trait_added", accepted, at)?;
    }
    Ok(())
}

/// The library checks the trait itself; only the catalog sees the types' own fields.
fn accept_base_trait(loaded: &mut Definitions, new_trait: &Trait) -> Result<(), TraitError> {
    loaded.catalog.check_trait_fields(&new_trait.fields)?;
    loaded.library.add_base(new_trait.clone())
}

fn add_types(
    connection: &Connection,
    loaded: &mut Definitions,
    types: &[RecordType],
    at: &str,
) -> Result<(), PackError> {
    for record_type in types {
        loaded
            .catalog
            .add(record_type.clone(), &loaded.library)
            .map_err(|source| PackError::Type {
                key: record_type.key.clone(),
                source,
            })?;
        definitions::insert(connection, Table::Types, record_type)?;
        log_schema_change(connection, "type_added", record_type, at)?;
    }
    Ok(())
}
