//! Records: the base fields of ADR-004 plus the values of the fields of the record's type.

mod base_rules;
mod edit;
mod error;
mod event;
mod schema;

#[cfg(test)]
mod tests;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::builtin::{BuiltinValue, BuiltinValues};
use crate::validation::FieldValues;

pub use edit::{FieldEdit, RecordEdit};
pub use error::RecordError;
pub use event::RecordEvent;
pub use schema::Schema;

/// Times are RFC 3339 strings given by the caller; the kernel never reads a clock.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Record {
    /// Opaque and never changing (ADR-010); events refer to it. The adapter generates it.
    pub id: String,
    /// The readable name from the type's prefix and the record's number (`CHG-12`, ADR-004).
    pub key: String,
    #[serde(rename = "type")]
    pub type_key: String,
    pub number: u64,
    pub title: String,
    pub description: String,
    pub state: String,
    pub created_at: String,
    pub updated_at: String,
    pub tags: Vec<String>,
    pub fields: FieldValues,
    /// Base values, not fields of the type; records written before 0.2 have none. Boxed, as most records hold
    /// none and every creation event carries a whole record.
    #[serde(default, skip_serializing_if = "BuiltinValues::is_empty")]
    pub builtin: Box<BuiltinValues>,
}

impl Record {
    /// Replays an event onto the record; a creation event carries the whole record, so it changes nothing.
    pub fn apply(&mut self, event: &RecordEvent) {
        match event {
            RecordEvent::Created { .. } => return,
            RecordEvent::FieldChanged { field, to, .. } => self.set_value(field, to.clone()),
            RecordEvent::Moved { to, .. } => self.state.clone_from(to),
            RecordEvent::FieldCleared { field, .. } => self.set_value(field, None),
            RecordEvent::TitleChanged { to, .. } => self.title.clone_from(to),
            RecordEvent::DescriptionChanged { to, .. } => self.description.clone_from(to),
            RecordEvent::Tagged { tag, .. } => self.add_tag(tag),
            RecordEvent::Untagged { tag, .. } => self.tags.retain(|held| held != tag),
            RecordEvent::BuiltinChanged { value, to, .. } => self.builtin.set(*value, to.clone()),
        }
        self.updated_at = event.at().to_owned();
    }

    /// One event per field of `fields` the record holds; applying them clears the fields (ADR-005).
    pub fn clearing_events(
        &self,
        fields: &[String],
        trait_key: &str,
        at: &str,
    ) -> Vec<RecordEvent> {
        let cleared = |field: &String| {
            Some(RecordEvent::FieldCleared {
                id: self.id.clone(),
                field: field.clone(),
                from: self.fields.get(field)?.clone(),
                trait_key: trait_key.to_owned(),
                at: at.to_owned(),
            })
        };
        fields.iter().filter_map(cleared).collect()
    }

    pub fn creation_event(&self) -> RecordEvent {
        RecordEvent::Created {
            record: self.clone(),
        }
    }

    fn set_value(&mut self, field: &str, value: Option<Value>) {
        match value {
            Some(value) => self.fields.insert(field.to_owned(), value),
            None => self.fields.remove(field),
        };
    }

    /// A tag is held once, so adding one the record has already changes nothing.
    fn add_tag(&mut self, tag: &str) {
        if !self.tags.iter().any(|held| held == tag) {
            self.tags.push(tag.to_owned());
        }
    }
}

/// What the caller supplies for a new record: the id (like the times) and the number; the state, `updated_at`
/// and the key follow from the type.
#[derive(Debug, Clone, PartialEq)]
pub struct NewRecord {
    pub id: String,
    pub number: u64,
    pub title: String,
    pub description: String,
    pub tags: Vec<String>,
    pub fields: FieldValues,
    pub builtin: BuiltinValues,
}

impl NewRecord {
    pub fn new(id: &str, number: u64, title: &str) -> Self {
        NewRecord {
            id: id.to_owned(),
            number,
            title: title.to_owned(),
            description: String::new(),
            tags: Vec::new(),
            fields: FieldValues::new(),
            builtin: BuiltinValues::default(),
        }
    }

    pub fn with_field(mut self, name: &str, value: Value) -> Self {
        self.fields.insert(name.to_owned(), value);
        self
    }

    pub fn with_builtin(mut self, value: BuiltinValue, text: &str) -> Self {
        self.builtin.set(value, Some(text.to_owned()));
        self
    }
}
