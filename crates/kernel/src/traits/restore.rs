//! What a trait removal leaves in the event log, and the values a restore sets again (ADR-005, ADR-006).

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::{RemovalPlan, Trait};
use crate::records::{Record, RecordEvent};

/// The `trait_removed` entry: the trait as it was removed and the plan that removed it. A restore reads
/// it back to put the trait, its type attachments and its `required_on` rules back.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TraitRemoval {
    #[serde(rename = "trait")]
    pub removed: Trait,
    pub plan: RemovalPlan,
}

/// A field and the value the removal cleared from it.
struct ClearedValue<'a> {
    field: &'a str,
    value: &'a Value,
}

impl TraitRemoval {
    pub fn trait_key(&self) -> &str {
        &self.removed.key
    }

    /// Whether any of `cleared` (the record's events logged by this removal) gives the record a value back.
    pub fn gives_values_back(&self, record: &Record, cleared: &[RecordEvent]) -> bool {
        !self.cleared_values(record, cleared).is_empty()
    }

    /// One `FieldChanged` per value the removal cleared from the record, setting it again; only the
    /// trait's fields of a record of a type the removal detached the trait from come back.
    pub fn restoring_events(
        &self,
        record: &Record,
        cleared: &[RecordEvent],
        at: &str,
    ) -> Vec<RecordEvent> {
        let restoring = |cleared: ClearedValue| RecordEvent::FieldChanged {
            id: record.id.clone(),
            field: cleared.field.to_owned(),
            from: record.fields.get(cleared.field).cloned(),
            to: Some(cleared.value.clone()),
            at: at.to_owned(),
        };
        let values = self.cleared_values(record, cleared);
        values.into_iter().map(restoring).collect()
    }

    fn cleared_values<'a>(
        &'a self,
        record: &Record,
        cleared: &'a [RecordEvent],
    ) -> Vec<ClearedValue<'a>> {
        if !self.plan.types.contains(&record.type_key) {
            return Vec::new();
        }
        let of_this_removal = |event: &'a RecordEvent| match event {
            RecordEvent::FieldCleared {
                id,
                field,
                from,
                trait_key,
                ..
            } if *id == record.id && *trait_key == self.removed.key && self.clears(field) => {
                Some(ClearedValue { field, value: from })
            }
            _ => None,
        };
        cleared.iter().filter_map(of_this_removal).collect()
    }

    fn clears(&self, field: &str) -> bool {
        self.plan.cleared_fields.iter().any(|name| name == field)
    }
}

#[cfg(test)]
mod tests;
