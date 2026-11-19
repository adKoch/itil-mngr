//! Exclusive time windows (REQ-003 §2.1): records that share the values of a trait's key fields must not hold
//! overlapping windows while they are open. The rule is general; reservations are one use of it.

mod check;
mod claim;

#[cfg(test)]
mod tests;

use serde::{Deserialize, Serialize};

use crate::records::Record;
use crate::types::TypeCatalog;

use claim::Claim;

/// Declared on a trait: `on` names its key field(s), `start` and `end` its datetime fields. A window is
/// half-open, from `start` up to but not including `end`, so one record may end when the next one starts.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExclusiveWindow {
    pub on: Vec<String>,
    pub start: String,
    pub end: String,
}

impl ExclusiveWindow {
    pub fn new(on: &[&str], start: &str, end: &str) -> Self {
        ExclusiveWindow {
            on: on.iter().map(|field| (*field).to_owned()).collect(),
            start: start.to_owned(),
            end: end.to_owned(),
        }
    }

    /// The records of `others` whose window overlaps `record`'s under this rule. Only records in a state of
    /// category new or active count, on both sides; a record without a key value or without both times holds
    /// no window. `others` is what the caller chose to compare (the kernel reads no database); the record
    /// itself, matched by id, is skipped.
    pub fn conflicts<'a>(
        &self,
        record: &Record,
        others: &'a [Record],
        catalog: &TypeCatalog,
    ) -> Vec<&'a Record> {
        let Some(held) = Claim::of(self, record, catalog) else {
            return Vec::new();
        };
        let collides = |other: &&Record| {
            other.id != record.id
                && Claim::of(self, other, catalog).is_some_and(|claim| claim.collides(&held))
        };
        others.iter().filter(collides).collect()
    }
}
