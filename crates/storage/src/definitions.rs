//! Traits and types are stored as JSON definitions, one row each, in the order they were added.

use kernel::{RecordType, Trait, TraitError, TraitLibrary, TraitOrigin, TypeCatalog};
use rusqlite::{Connection, params};
use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::StorageError;

#[derive(Debug, Clone, Copy)]
pub(crate) enum Table {
    Traits,
    Types,
}

impl Table {
    fn name(self) -> &'static str {
        match self {
            Table::Traits => "traits",
            Table::Types => "types",
        }
    }
}

/// Reads every definition back; the kernel's types refuse stored JSON with unknown keys.
pub(crate) fn read_all<T: DeserializeOwned>(
    connection: &Connection,
    table: Table,
) -> Result<Vec<T>, StorageError> {
    let sql = format!("SELECT definition FROM {} ORDER BY rowid", table.name());
    let mut statement = connection.prepare(&sql)?;
    let texts = statement
        .query_map([], |row| row.get::<_, String>(0))?
        .collect::<Result<Vec<_>, _>>()?;
    let definitions = texts.iter().map(|text| serde_json::from_str(text));
    Ok(definitions.collect::<Result<_, _>>()?)
}

pub(crate) fn insert(
    connection: &Connection,
    table: Table,
    definition: &(impl Serialize + Named),
) -> Result<(), StorageError> {
    let sql = format!(
        "INSERT INTO {} (name, definition) VALUES (?1, ?2)",
        table.name()
    );
    let text = serde_json::to_string(definition)?;
    connection.execute(&sql, params![definition.table_key(), text])?;
    Ok(())
}

pub(crate) fn replace(
    connection: &Connection,
    table: Table,
    definition: &(impl Serialize + Named),
) -> Result<(), StorageError> {
    let sql = format!(
        "UPDATE {} SET definition = ?2 WHERE name = ?1",
        table.name()
    );
    let text = serde_json::to_string(definition)?;
    connection.execute(&sql, params![definition.table_key(), text])?;
    Ok(())
}

pub(crate) fn delete(
    connection: &Connection,
    table: Table,
    name: &str,
) -> Result<(), StorageError> {
    let sql = format!("DELETE FROM {} WHERE name = ?1", table.name());
    connection.execute(&sql, [name])?;
    Ok(())
}

/// What a definition is called in its table.
pub(crate) trait Named {
    fn table_key(&self) -> &str;
}

impl Named for Trait {
    fn table_key(&self) -> &str {
        &self.key
    }
}

impl Named for RecordType {
    fn table_key(&self) -> &str {
        &self.key
    }
}

/// Rebuilds the library by adding the stored traits again, so the kernel checks what it reads; rules that apply
/// to new definitions only (plain field names) are left to the write paths.
pub(crate) fn load_library(connection: &Connection) -> Result<TraitLibrary, StorageError> {
    let mut library = TraitLibrary::new();
    for stored in read_all::<Trait>(connection, Table::Traits)? {
        library.add_stored(stored)?;
    }
    Ok(library)
}

/// Adds the trait as what its `origin` says: a base or a custom one.
pub(crate) fn add_to_library(
    library: &mut TraitLibrary,
    new_trait: Trait,
) -> Result<(), TraitError> {
    match new_trait.origin {
        TraitOrigin::Base => library.add_base(new_trait),
        TraitOrigin::Custom => library.add_custom(new_trait),
    }
}

/// The library and the catalog as stored, loaded together.
pub(crate) struct Definitions {
    pub(crate) library: TraitLibrary,
    pub(crate) catalog: TypeCatalog,
}

pub(crate) fn load_definitions(connection: &Connection) -> Result<Definitions, StorageError> {
    let library = load_library(connection)?;
    let catalog = load_catalog(connection, &library)?;
    Ok(Definitions { library, catalog })
}

pub(crate) fn load_catalog(
    connection: &Connection,
    library: &TraitLibrary,
) -> Result<TypeCatalog, StorageError> {
    let mut catalog = TypeCatalog::new();
    for stored in read_all::<RecordType>(connection, Table::Types)? {
        catalog.add_stored(stored, library)?;
    }
    Ok(catalog)
}
