//! Reads `--set name=value` by the kind of the named field; the kernel then checks the values (ADR-008). A name no
//! field has but a built-in value has (`assignee`, `assignment_group`, `due`, `scope`) sets the built-in value, so 0.1
//! scripts keep working (Leader, 2026-10-13).

use jiff::Timestamp;
use kernel::{
    BuiltinEdit, BuiltinValue, FieldDefinition, FieldEdit, FieldKind, LocalNow, RecordEdit,
    read_time,
};
use serde_json::Value;

use crate::failure::Failure;

/// One `--set name=value`: a field with the value read by its kind, or a built-in value as text.
#[derive(Debug, PartialEq)]
pub enum Assignment {
    Field { field: String, value: Value },
    Builtin { value: BuiltinValue, text: String },
}

impl Assignment {
    pub fn into_edit(self) -> RecordEdit {
        match self {
            Assignment::Field { field, value } => RecordEdit::Field(FieldEdit::set(&field, value)),
            Assignment::Builtin { value, text } => {
                RecordEdit::Builtin(BuiltinEdit::set(value, &text))
            }
        }
    }
}

/// `--clear name`: a field, or a built-in value when no field has the name. A name neither has is passed on as a
/// field, so the kernel refuses it as unknown.
pub fn clear_edit(name: &str, fields: &[FieldDefinition]) -> RecordEdit {
    match builtin_alias(name, fields) {
        Some(value) => RecordEdit::Builtin(BuiltinEdit::clear(value)),
        None => RecordEdit::Field(FieldEdit::clear(name)),
    }
}

/// The built-in value a name stands for when no field of the type has it; a 0.1 database whose types still have
/// the `assignment` trait keeps its fields.
fn builtin_alias(name: &str, fields: &[FieldDefinition]) -> Option<BuiltinValue> {
    let is_field = fields.iter().any(|field| field.name == name);
    BuiltinValue::named(name).filter(|_| !is_field)
}

/// Reads every assignment and refuses with all the unreadable ones at once. A name no field has is
/// passed on as text, so the kernel names it as unknown, like for every other command.
pub fn read_assignments(
    raw: &[String],
    fields: &[FieldDefinition],
    local: &LocalNow,
) -> Result<Vec<Assignment>, Failure> {
    let read = read_each_assignment(raw, fields, local);
    if read.unreadable.is_empty() {
        return Ok(read.readable);
    }
    Err(Failure::rejected(
        "the values cannot be read",
        read.unreadable,
    ))
}

/// The assignments that could be read, and a description of each one that could not.
#[derive(Debug, Default)]
pub struct ReadAssignments {
    pub readable: Vec<Assignment>,
    pub unreadable: Vec<String>,
}

/// Reads every assignment it can and describes each one it cannot, so a caller can list the kernel's
/// problems with the readable ones next to them. Typed times (`+2h`) are read at `local`.
pub fn read_each_assignment(
    raw: &[String],
    fields: &[FieldDefinition],
    local: &LocalNow,
) -> ReadAssignments {
    let mut read = ReadAssignments::default();
    for text in raw {
        match read_assignment(text, fields, local) {
            Ok(assignment) => read.readable.push(assignment),
            Err(problem) => read.unreadable.push(problem),
        }
    }
    read
}

fn read_assignment(
    text: &str,
    fields: &[FieldDefinition],
    local: &LocalNow,
) -> Result<Assignment, String> {
    let (name, value) = text
        .split_once('=')
        .ok_or_else(|| format!("\"{text}\" is not written name=value"))?;
    let named = |reason| format!("{name}: {reason}");
    if let Some(builtin) = builtin_alias(name, fields) {
        return read_builtin(builtin, value, local).map_err(named);
    }
    let value = read_value(kind_of(name, fields), value, local).map_err(named)?;
    Ok(Assignment::Field {
        field: name.to_owned(),
        value,
    })
}

/// A built-in value as text; the due is read as a typed time, the others are names.
fn read_builtin(builtin: BuiltinValue, text: &str, local: &LocalNow) -> Result<Assignment, String> {
    let text = match builtin {
        BuiltinValue::Due => read_typed_time(text, local)?,
        _ => text.to_owned(),
    };
    Ok(Assignment::Builtin {
        value: builtin,
        text,
    })
}

/// The kind of the named field; text for a name no field has, so the kernel names it as unknown.
fn kind_of<'f>(name: &str, fields: &'f [FieldDefinition]) -> &'f FieldKind {
    fields
        .iter()
        .find(|field| field.name == name)
        .map_or(&FieldKind::Text, |field| &field.kind)
}

/// The text read by the kind, as `--set` and `record list --where` take it.
pub(super) fn read_value(kind: &FieldKind, text: &str, local: &LocalNow) -> Result<Value, String> {
    match kind {
        FieldKind::Number => read_number(text),
        FieldKind::Bool => read_bool(text),
        FieldKind::Datetime => read_typed_time(text, local).map(Value::String),
        FieldKind::List(item) => read_list(item, text, local),
        _ => Ok(Value::String(text.to_owned())),
    }
}

/// An exact time as 0.2 took it (RFC 3339) is kept as typed, so it is stored the same; any other form
/// (`+2h`, `today 14:00`, a local ISO 8601 time) becomes the UTC time it names (REQ-003 §2.2).
pub(super) fn read_typed_time(text: &str, local: &LocalNow) -> Result<String, String> {
    if text.parse::<Timestamp>().is_ok() {
        return Ok(text.to_owned());
    }
    read_time(text, local)
        .map(|moment| moment.to_string())
        .map_err(|error| error.to_string())
}

fn read_number(text: &str) -> Result<Value, String> {
    if let Ok(whole) = text.parse::<i64>() {
        return Ok(Value::from(whole));
    }
    text.parse::<f64>()
        .ok()
        .and_then(serde_json::Number::from_f64)
        .map(Value::Number)
        .ok_or_else(|| format!("\"{text}\" is not a number"))
}

fn read_bool(text: &str) -> Result<Value, String> {
    text.parse::<bool>()
        .map(Value::Bool)
        .map_err(|_| format!("\"{text}\" is not true or false"))
}

/// Items are separated by commas; nothing at all is the empty list.
fn read_list(item_kind: &FieldKind, text: &str, local: &LocalNow) -> Result<Value, String> {
    if text.is_empty() {
        return Ok(Value::Array(Vec::new()));
    }
    text.split(',')
        .map(|item| read_value(item_kind, item.trim(), local))
        .collect::<Result<Vec<_>, _>>()
        .map(Value::Array)
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod time_tests;

#[cfg(test)]
pub(super) mod test_clock;
