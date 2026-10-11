//! Field edits and the events that apply them to a record.

use serde_json::Value;

use super::{Record, RecordEvent};

/// Change a field to a value; `None` clears it.
#[derive(Debug, Clone, PartialEq)]
pub struct FieldEdit {
    pub field: String,
    pub value: Option<Value>,
}

impl FieldEdit {
    pub fn set(field: &str, value: Value) -> Self {
        FieldEdit {
            field: field.to_owned(),
            value: Some(value),
        }
    }

    pub fn clear(field: &str) -> Self {
        FieldEdit {
            field: field.to_owned(),
            value: None,
        }
    }

    pub fn is_clearing(&self) -> bool {
        self.value.is_none()
    }
}

/// Applies the edits in order and returns one event per edit that changed a value; an edit that leaves the
/// value as it is (clearing an empty field, say) has no event, so nothing is logged for it.
pub(super) fn apply_edits(
    record: &mut Record,
    edits: Vec<FieldEdit>,
    at: &str,
) -> Vec<RecordEvent> {
    edits
        .into_iter()
        .filter_map(|edit| apply_edit(record, edit, at))
        .collect()
}

fn apply_edit(record: &mut Record, edit: FieldEdit, at: &str) -> Option<RecordEvent> {
    let from = record.fields.get(&edit.field).cloned();
    if from == edit.value {
        return None;
    }
    let event = RecordEvent::FieldChanged {
        id: record.id.clone(),
        field: edit.field,
        from,
        to: edit.value,
        at: at.to_owned(),
    };
    record.apply(&event);
    Some(event)
}
