//! What one open record holds under a rule: its key values and its window.

use jiff::Timestamp;
use serde_json::Value;

use super::ExclusiveWindow;
use crate::records::Record;
use crate::types::{StateCategory, TypeCatalog};

pub(super) struct Claim<'a> {
    key: Vec<&'a Value>,
    start: Timestamp,
    end: Timestamp,
}

impl<'a> Claim<'a> {
    /// `None` when the record is not open or lacks a key value or a time.
    pub(super) fn of(
        rule: &ExclusiveWindow,
        record: &'a Record,
        catalog: &TypeCatalog,
    ) -> Option<Claim<'a>> {
        if !is_open(record, catalog) {
            return None;
        }
        let key = rule.on.iter().map(|field| value_of(record, field));
        Some(Claim {
            key: key.collect::<Option<_>>()?,
            start: moment_of(record, &rule.start)?,
            end: moment_of(record, &rule.end)?,
        })
    }

    /// Same key and overlapping half-open windows; a window that ends where the other starts does not collide.
    pub(super) fn collides(&self, other: &Claim) -> bool {
        self.key == other.key && self.start < other.end && other.start < self.end
    }
}

/// A record of a type or state the catalog does not know counts as not open: nothing can be said about it.
fn is_open(record: &Record, catalog: &TypeCatalog) -> bool {
    let category = catalog
        .get(&record.type_key)
        .and_then(|record_type| record_type.workflow.category_of(&record.state));
    matches!(category, Some(StateCategory::New | StateCategory::Active))
}

/// A JSON null counts as no value, as everywhere in the record's fields.
fn value_of<'a>(record: &'a Record, field: &str) -> Option<&'a Value> {
    record.fields.get(field).filter(|value| !value.is_null())
}

/// An unparsable time is the field's own validation problem; here it simply holds no window.
fn moment_of(record: &Record, field: &str) -> Option<Timestamp> {
    value_of(record, field)?.as_str()?.parse().ok()
}
