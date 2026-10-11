//! The changes the kernel accepts, as events storage can append to the event log (ADR-006).

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::Record;

/// `None` as a field's old or new value means the field had no value, or has none now.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "event", rename_all = "snake_case")]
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
}
