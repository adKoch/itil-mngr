//! The changes the kernel accepts, as events storage can append to the event log (ADR-006).

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::Record;
use crate::builtin::BuiltinValue;

/// `None` as a field's old or new value means the field had no value, or has none now.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "event", rename_all = "snake_case", deny_unknown_fields)]
pub enum RecordEvent {
    Created {
        record: Record,
    },
    FieldChanged {
        id: String,
        field: String,
        from: Option<Value>,
        to: Option<Value>,
        at: String,
    },
    Moved {
        id: String,
        from: String,
        to: String,
        at: String,
    },
    /// A trait removal took the field off the record; `from` is the value it held, kept so the
    /// removal can be undone (ADR-005).
    FieldCleared {
        id: String,
        field: String,
        from: Value,
        trait_key: String,
        at: String,
    },
    TitleChanged {
        id: String,
        from: String,
        to: String,
        at: String,
    },
    /// An empty description is no description.
    DescriptionChanged {
        id: String,
        from: String,
        to: String,
        at: String,
    },
    Tagged {
        id: String,
        tag: String,
        at: String,
    },
    Untagged {
        id: String,
        tag: String,
        at: String,
    },
    /// A value of a built-in trait (scope, assignee, group, due) changed; `None` is no value.
    BuiltinChanged {
        id: String,
        value: BuiltinValue,
        from: Option<String>,
        to: Option<String>,
        at: String,
    },
}

impl RecordEvent {
    /// The name of the event's kind, as in its serialised form.
    pub fn kind(&self) -> &'static str {
        match self {
            RecordEvent::Created { .. } => "created",
            RecordEvent::FieldChanged { .. } => "field_changed",
            RecordEvent::Moved { .. } => "moved",
            RecordEvent::FieldCleared { .. } => "field_cleared",
            RecordEvent::TitleChanged { .. } => "title_changed",
            RecordEvent::DescriptionChanged { .. } => "description_changed",
            RecordEvent::Tagged { .. } => "tagged",
            RecordEvent::Untagged { .. } => "untagged",
            RecordEvent::BuiltinChanged { .. } => "builtin_changed",
        }
    }

    /// When it happened.
    pub fn at(&self) -> &str {
        match self {
            RecordEvent::Created { record } => &record.created_at,
            RecordEvent::FieldChanged { at, .. }
            | RecordEvent::Moved { at, .. }
            | RecordEvent::FieldCleared { at, .. }
            | RecordEvent::TitleChanged { at, .. }
            | RecordEvent::DescriptionChanged { at, .. }
            | RecordEvent::Tagged { at, .. }
            | RecordEvent::Untagged { at, .. }
            | RecordEvent::BuiltinChanged { at, .. } => at,
        }
    }
}
