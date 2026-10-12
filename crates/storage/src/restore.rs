//! Undoing a trait removal from the event log: the trait, its place in the types and the values it
//! cleared come back (ADR-005, ADR-006).

mod removal_log;

use kernel::{RemovalPlan, TraitRemoval};
use rusqlite::Connection;

use crate::definitions::{self, Definitions, Table};
use crate::removal::apply_and_log;
use crate::schema_changes::{accepted_trait, log_schema_change};
use crate::{Database, StorageError};

use self::removal_log::ClearedRecord;

/// What a restore does: the plan it carries out (types the trait goes back to, fields, `required_on`
/// rules) and the keys of the records whose values come back.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RestoreImpact {
    pub plan: RemovalPlan,
    pub records_getting_values: Vec<String>,
}

/// The most recent removal of a trait, with the records whose values it cleared.
struct Restoration {
    removal: TraitRemoval,
    cleared: Vec<ClearedRecord>,
}

impl Database {
    /// Reports what restoring the most recently removed trait `key` would do; refuses what
    /// `restore_trait` refuses, and changes nothing.
    pub fn plan_trait_restore(&self, key: &str) -> Result<RestoreImpact, StorageError> {
        let loaded = definitions::load_definitions(&self.connection)?;
        let restoration = restoration_of(&self.connection, key)?;
        let plan = loaded
            .catalog
            .plan_restore(&restoration.removal, &loaded.library)?;
        Ok(restoration.impact(plan))
    }

    /// Restores the most recent removal of `key` in one transaction: the trait at its version, its type
    /// attachments and `required_on` rules, and every value it cleared, each logged as a field change.
    pub fn restore_trait(&mut self, key: &str, at: &str) -> Result<RestoreImpact, StorageError> {
        self.write(|connection| {
            let mut loaded = definitions::load_definitions(connection)?;
            let restoration = restoration_of(connection, key)?;
            let removal = &restoration.removal;
            let plan = loaded.catalog.restore_trait(removal, &mut loaded.library)?;
            save_definitions(connection, &loaded, &plan)?;
            restoration.give_values_back(connection, at)?;
            log_schema_change(connection, "trait_restored", removal, at)?;
            Ok(restoration.impact(plan))
        })
    }
}

fn restoration_of(connection: &Connection, key: &str) -> Result<Restoration, StorageError> {
    let (position, removal) = removal_log::last_removal(connection, key)?;
    let cleared = removal_log::records_cleared_by(connection, position, &removal)?;
    Ok(Restoration { removal, cleared })
}

fn save_definitions(
    connection: &Connection,
    loaded: &Definitions,
    plan: &RemovalPlan,
) -> Result<(), StorageError> {
    let restored = accepted_trait(&loaded.library, &plan.trait_key)?;
    definitions::insert(connection, Table::Traits, restored)?;
    for record_type in plan.types.iter().filter_map(|key| loaded.catalog.get(key)) {
        definitions::replace(connection, Table::Types, record_type)?;
    }
    Ok(())
}

impl Restoration {
    /// Sets every cleared value again, each with a `field_changed` event.
    fn give_values_back(&self, connection: &Connection, at: &str) -> Result<(), StorageError> {
        for cleared in &self.cleared {
            let events = self
                .removal
                .restoring_events(&cleared.record, &cleared.events, at);
            apply_and_log(connection, cleared.record.clone(), &events)?;
        }
        Ok(())
    }

    fn impact(&self, plan: RemovalPlan) -> RestoreImpact {
        let gets_values = |cleared: &&ClearedRecord| {
            self.removal
                .gives_values_back(&cleared.record, &cleared.events)
        };
        let records_getting_values = self
            .cleared
            .iter()
            .filter(gets_values)
            .map(|cleared| cleared.record.key.clone())
            .collect();
        RestoreImpact {
            plan,
            records_getting_values,
        }
    }
}
