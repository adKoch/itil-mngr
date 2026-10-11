//! Reads `--set name=value` by the kind of the named field; the kernel then checks the values (ADR-008).

use kernel::{FieldDefinition, FieldKind};
use serde_json::Value;

use crate::failure::Failure;

/// One `--set name=value`, with the value read by the kind of the field.
#[derive(Debug, PartialEq)]
pub struct Assignment {
    pub field: String,
    pub value: Value,
}

/// Reads every assignment and refuses with all the unreadable ones at once. A name no field has is
/// passed on as text, so the kernel names it as unknown, like for every other command.
pub fn read_assignments(
    raw: &[String],
    fields: &[FieldDefinition],
) -> Result<Vec<Assignment>, Failure> {
    let (readable, unreadable): (Vec<_>, Vec<_>) = raw
        .iter()
        .map(|text| read_assignment(text, fields))
        .partition(Result::is_ok);
    if unreadable.is_empty() {
        return Ok(readable.into_iter().flatten().collect());
    }
    let problems = unreadable.into_iter().filter_map(Result::err).collect();
    Err(Failure::rejected("the values cannot be read", problems))
}

fn read_assignment(text: &str, fields: &[FieldDefinition]) -> Result<Assignment, String> {
    let (name, value) = text
        .split_once('=')
        .ok_or_else(|| format!("\"{text}\" is not written name=value"))?;
    let kind = fields
        .iter()
        .find(|field| field.name == name)
        .map_or(&FieldKind::Text, |field| &field.kind);
    let value = read_value(kind, value).map_err(|reason| format!("{name}: {reason}"))?;
    Ok(Assignment {
        field: name.to_owned(),
        value,
    })
}

fn read_value(kind: &FieldKind, text: &str) -> Result<Value, String> {
    match kind {
        FieldKind::Number => read_number(text),
        FieldKind::Bool => read_bool(text),
        FieldKind::List(item) => read_list(item, text),
        _ => Ok(Value::String(text.to_owned())),
    }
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
fn read_list(item_kind: &FieldKind, text: &str) -> Result<Value, String> {
    if text.is_empty() {
        return Ok(Value::Array(Vec::new()));
    }
    text.split(',')
        .map(|item| read_value(item_kind, item.trim()))
        .collect::<Result<Vec<_>, _>>()
        .map(Value::Array)
}

#[cfg(test)]
mod tests;
