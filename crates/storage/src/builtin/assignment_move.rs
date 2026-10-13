//! Turning the built-in assignment on in a database made by 0.1: the values of its old `assignment` trait become
//! built-in values and the trait is removed like `remove_trait` removes one, in the mode change's transaction.

use kernel::{
    Record, RecordEvent, TraitRemoval, TypeCatalog, moving_events_of, old_assignment_removal,
};
use rusqlite::Connection;

use super::{BuiltinModeError, rules};
use crate::definitions::{self, Table};
use crate::removal::apply_and_log;
use crate::schema_changes::log_schema_change;
use crate::{StorageError, record_table};

/// Run after the new mode is written, so the values are checked against it. Nothing to move without the old trait.
pub(super) fn move_old_assignment(
    connection: &Connection,
    at: &str,
) -> Result<(), BuiltinModeError> {
    let loaded = definitions::load_definitions(connection)?;
    let Some(removal) = old_assignment_removal(&loaded.library, &loaded.catalog) else {
        return Ok(());
    };
    move_values(connection, &removal, at)?;
    detach_and_delete(connection, loaded.catalog, &removal)?;
    clear_then_log_removal(connection, &removal, at)?;
    Ok(())
}

/// Every record is checked before any is changed, so a refusal names them all.
fn move_values(
    connection: &Connection,
    removal: &TraitRemoval,
    at: &str,
) -> Result<(), BuiltinModeError> {
    let records = records_using(connection, removal)?;
    let moves = moving_events_of(&records, &rules(connection)?, at)?;
    for (record, events) in records.into_iter().zip(&moves) {
        apply_and_log(connection, record, events)?;
    }
    Ok(())
}

fn detach_and_delete(
    connection: &Connection,
    mut catalog: TypeCatalog,
    removal: &TraitRemoval,
) -> Result<(), StorageError> {
    catalog.detach_trait(&removal.removed);
    let detached = removal.plan.types.iter().filter_map(|key| catalog.get(key));
    for record_type in detached {
        definitions::replace(connection, Table::Types, record_type)?;
    }
    definitions::delete(connection, Table::Traits, &removal.removed.key)
}

fn records_using(
    connection: &Connection,
    removal: &TraitRemoval,
) -> Result<Vec<Record>, StorageError> {
    let mut records = Vec::new();
    for type_key in &removal.plan.types {
        records.extend(record_table::of_type(connection, type_key)?);
    }
    Ok(records)
}

/// As in `remove_trait`, nothing is logged between the cleared values and the `trait_removed` entry, so a restore
/// finds them (`../restore/removal_log.rs`); the moved values were logged before the run.
fn clear_then_log_removal(
    connection: &Connection,
    removal: &TraitRemoval,
    at: &str,
) -> Result<(), StorageError> {
    let plan = &removal.plan;
    for record in records_using(connection, removal)? {
        let events: Vec<RecordEvent> =
            record.clearing_events(&plan.cleared_fields, &plan.trait_key, at);
        apply_and_log(connection, record, &events)?;
    }
    log_schema_change(connection, "trait_removed", removal, at)
}
