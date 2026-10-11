//! The changes the kernel accepts, as events storage can append to the event log (ADR-006).

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::Record;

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
}

impl RecordEvent {
    /// The name of the event's kind, as in its serialised form.
    pub fn kind(&self) -> &'static str {
        match self {
            RecordEvent::Created { .. } => "created",
            RecordEvent::FieldChanged { .. } => "field_changed",
            RecordEvent::Moved { .. } => "moved",
            RecordEvent::FieldCleared { .. } => "field_cleared",
        }
    }

    /// When it happened.
    pub fn at(&self) -> &str {
        match self {
            RecordEvent::Created { record } => &record.created_at,
            RecordEvent::FieldChanged { at, .. }
            | RecordEvent::Moved { at, .. }
            | RecordEvent::FieldCleared { at, .. } => at,
        }
    }
}
