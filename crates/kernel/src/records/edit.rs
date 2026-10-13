//! Record edits and the events that apply them to a record.

use serde_json::Value;

use super::{Record, RecordEvent};
use crate::builtin::BuiltinEdit;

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

/// One edit of a record: of its base record (ADR-004: title, description, tags, built-in values) or of a field of
/// its type.
#[derive(Debug, Clone, PartialEq)]
pub enum RecordEdit {
    Title(String),
    Description(String),
    /// Adds the tag; a tag the record has already is left as it is.
    Tag(String),
    /// Removes the tag; a tag the record does not have is left as it is.
    Untag(String),
    Field(FieldEdit),
    /// Scope, assignee, group or due: base values of every record (REQ-002 §2.1).
    Builtin(BuiltinEdit),
}

impl From<BuiltinEdit> for RecordEdit {
    fn from(edit: BuiltinEdit) -> Self {
        RecordEdit::Builtin(edit)
    }
}

impl From<FieldEdit> for RecordEdit {
    fn from(edit: FieldEdit) -> Self {
        RecordEdit::Field(edit)
    }
}

/// Applies the edits in order and returns one event per edit that changed the record; an edit that leaves it as
/// it is (clearing an empty field, adding a tag it has) has no event, so nothing is logged for it.
pub(super) fn apply_edits(
    record: &mut Record,
    edits: Vec<RecordEdit>,
    at: &str,
) -> Vec<RecordEvent> {
    edits
        .into_iter()
        .filter_map(|edit| {
            let event = event_of(record, edit, at)?;
            record.apply(&event);
            Some(event)
        })
        .collect()
}

fn event_of(record: &Record, edit: RecordEdit, at: &str) -> Option<RecordEvent> {
    let id = record.id.clone();
    let at = at.to_owned();
    match edit {
        RecordEdit::Title(to) => (record.title != to).then(|| RecordEvent::TitleChanged {
            id,
            from: record.title.clone(),
            to,
            at,
        }),
        RecordEdit::Description(to) => {
            (record.description != to).then(|| RecordEvent::DescriptionChanged {
                id,
                from: record.description.clone(),
                to,
                at,
            })
        }
        RecordEdit::Tag(tag) => {
            (!record.tags.contains(&tag)).then_some(RecordEvent::Tagged { id, tag, at })
        }
        RecordEdit::Untag(tag) => {
            record
                .tags
                .contains(&tag)
                .then_some(RecordEvent::Untagged { id, tag, at })
        }
        RecordEdit::Field(edit) => field_event(record, edit, id, at),
        RecordEdit::Builtin(edit) => builtin_event(record, edit, id, at),
    }
}

fn field_event(record: &Record, edit: FieldEdit, id: String, at: String) -> Option<RecordEvent> {
    let from = record.fields.get(&edit.field).cloned();
    (from != edit.value).then_some(RecordEvent::FieldChanged {
        id,
        field: edit.field,
        from,
        to: edit.value,
        at,
    })
}

fn builtin_event(
    record: &Record,
    edit: BuiltinEdit,
    id: String,
    at: String,
) -> Option<RecordEvent> {
    let from = record.builtin.get(edit.value).map(str::to_owned);
    (from != edit.text).then_some(RecordEvent::BuiltinChanged {
        id,
        value: edit.value,
        from,
        to: edit.text,
        at,
    })
}
