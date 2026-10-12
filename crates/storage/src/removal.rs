//! Removing a custom trait: its fields leave every record, and the cleared values stay in the event log (ADR-005).

use kernel::{Record, RecordEvent, RemovalPlan, TraitRemoval, TypeCatalog};
use rusqlite::Connection;

use crate::definitions::{self, Definitions, Table};
use crate::schema_changes::log_schema_change;
use crate::{Database, StorageError, event_log, record_table};

/// What a removal does: the kernel's plan (types, fields, `required_on` rules) and how many records of
/// each using type hold a value in the fields.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemovalImpact {
    pub plan: RemovalPlan,
    pub records_holding_values: Vec<RecordsHolding>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordsHolding {
    pub type_key: String,
    pub records: usize,
}

/// A plan being carried out at a time: what every cleared record is changed by.
struct Clearing<'a> {
    plan: &'a RemovalPlan,
    at: &'a str,
}

impl Database {
    /// Reports what removing the trait would do; changes nothing.
    pub fn plan_trait_removal(&self, key: &str) -> Result<RemovalImpact, StorageError> {
        let loaded = definitions::load_definitions(&self.connection)?;
        impact_of(&self.connection, &loaded, key)
    }

    /// Removes the custom trait, clears its fields from every record and takes them out of the
    /// `required_on` rules, all in one transaction. Each cleared value is logged with its record.
    pub fn remove_trait(&mut self, key: &str, at: &str) -> Result<RemovalImpact, StorageError> {
        self.write(|connection| {
            let mut loaded = definitions::load_definitions(connection)?;
            let impact = impact_of(connection, &loaded, key)?;
            let removed = loaded.library.remove(key)?;
            loaded.catalog.detach_trait(&removed);
            save_detached_types(connection, &loaded.catalog, &impact.plan)?;
            definitions::delete(connection, Table::Traits, key)?;
            let removal = TraitRemoval {
                removed,
                plan: impact.plan.clone(),
            };
            clear_records_then_log_removal(connection, &removal, at)?;
            Ok(impact)
        })
    }
}

fn impact_of(
    connection: &Connection,
    loaded: &Definitions,
    key: &str,
) -> Result<RemovalImpact, StorageError> {
    let plan = loaded.catalog.plan_removal(key, &loaded.library)?;
    let mut records_holding_values = Vec::new();
    for type_key in &plan.types {
        let records = record_table::of_type(connection, type_key)?;
        let holding = records
            .iter()
            .filter(|record| holds_value(record, &plan))
            .count();
        records_holding_values.push(RecordsHolding {
            type_key: type_key.clone(),
            records: holding,
        });
    }
    Ok(RemovalImpact {
        plan,
        records_holding_values,
    })
}

fn holds_value(record: &Record, plan: &RemovalPlan) -> bool {
    let holds = |field: &String| {
        record
            .fields
            .get(field)
            .is_some_and(|value| !value.is_null())
    };
    plan.cleared_fields.iter().any(holds)
}

fn save_detached_types(
    connection: &Connection,
    catalog: &TypeCatalog,
    plan: &RemovalPlan,
) -> Result<(), StorageError> {
    for record_type in plan.types.iter().filter_map(|key| catalog.get(key)) {
        definitions::replace(connection, Table::Types, record_type)?;
    }
    Ok(())
}

/// Nothing may be logged between the cleared values and the `trait_removed` entry: a restore takes the
/// run of `field_cleared` events right before the entry as the removal's own (`restore/removal_log.rs`).
fn clear_records_then_log_removal(
    connection: &Connection,
    removal: &TraitRemoval,
    at: &str,
) -> Result<(), StorageError> {
    let clearing = Clearing {
        plan: &removal.plan,
        at,
    };
    clear_records(connection, &clearing)?;
    log_schema_change(connection, "trait_removed", removal, at)
}

fn clear_records(connection: &Connection, clearing: &Clearing) -> Result<(), StorageError> {
    for type_key in &clearing.plan.types {
        for record in record_table::of_type(connection, type_key)? {
            clear_record(connection, record, clearing)?;
        }
    }
    Ok(())
}

fn clear_record(
    connection: &Connection,
    record: Record,
    clearing: &Clearing,
) -> Result<(), StorageError> {
    let plan = clearing.plan;
    let events = record.clearing_events(&plan.cleared_fields, &plan.trait_key, clearing.at);
    apply_and_log(connection, record, &events)
}

/// Applies the events to the record and logs each of them, then saves the record if any changed it.
/// Removal and restore both change records this way.
pub(crate) fn apply_and_log(
    connection: &Connection,
    mut record: Record,
    events: &[RecordEvent],
) -> Result<(), StorageError> {
    for event in events {
        record.apply(event);
        event_log::append_for_record(connection, &record.id, event)?;
    }
    if !events.is_empty() {
        record_table::update(connection, &record)?;
    }
    Ok(())
}
