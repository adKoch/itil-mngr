//! Removing a custom trait: its fields leave every record, and the cleared values stay in the event log (ADR-005).

use kernel::{Record, RemovalPlan, TypeCatalog};
use rusqlite::Connection;
use serde_json::json;

use crate::definitions::{self, Table};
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

impl Database {
    /// Reports what removing the trait would do; changes nothing.
    pub fn plan_trait_removal(&self, key: &str) -> Result<RemovalImpact, StorageError> {
        let library = definitions::load_library(&self.connection)?;
        let catalog = definitions::load_catalog(&self.connection, &library)?;
        impact_of(&self.connection, &catalog, &library, key)
    }

    /// Removes the custom trait, clears its fields from every record and takes them out of the
    /// `required_on` rules, all in one transaction. Each cleared value is logged with its record.
    pub fn remove_trait(&mut self, key: &str, at: &str) -> Result<RemovalImpact, StorageError> {
        self.write(|connection| {
            let mut library = definitions::load_library(connection)?;
            let mut catalog = definitions::load_catalog(connection, &library)?;
            let impact = impact_of(connection, &catalog, &library, key)?;
            let removed = library.remove(key)?;
            catalog.detach_trait(&removed);
            clear_records(connection, &impact.plan, at)?;
            save_detached_types(connection, &catalog, &impact.plan)?;
            definitions::delete(connection, Table::Traits, key)?;
            let payload = json!({ "trait": removed, "plan": impact.plan });
            log_schema_change(connection, "trait_removed", &payload, at)?;
            Ok(impact)
        })
    }
}

fn impact_of(
    connection: &Connection,
    catalog: &TypeCatalog,
    library: &kernel::TraitLibrary,
    key: &str,
) -> Result<RemovalImpact, StorageError> {
    let plan = catalog.plan_removal(key, library)?;
    let mut records_holding_values = Vec::new();
    for type_key in &plan.types {
        let records = record_table::of_type(connection, type_key)?;
        let holding = records.iter().filter(|r| holds_value(r, &plan)).count();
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
    let holds = |field: &String| record.fields.get(field).is_some_and(|v| !v.is_null());
    plan.cleared_fields.iter().any(holds)
}

fn clear_records(
    connection: &Connection,
    plan: &RemovalPlan,
    at: &str,
) -> Result<(), StorageError> {
    for type_key in &plan.types {
        for record in record_table::of_type(connection, type_key)? {
            clear_record(connection, record, plan, at)?;
        }
    }
    Ok(())
}

fn clear_record(
    connection: &Connection,
    mut record: Record,
    plan: &RemovalPlan,
    at: &str,
) -> Result<(), StorageError> {
    let events = record.clearing_events(&plan.cleared_fields, &plan.trait_key, at);
    for event in &events {
        record.apply(event);
        event_log::append_for_record(connection, &record.id, event)?;
    }
    if !events.is_empty() {
        record_table::update(connection, &record)?;
    }
    Ok(())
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
