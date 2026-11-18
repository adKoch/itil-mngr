//! Values as people read them: every stored time written in the people's form (`19.11.2026 09:00`, REQ-003 §6)
//! by the context's `TimeWriter`; the JSON output keeps the stored values.

use kernel::{BuiltinValue, FieldKind};
use serde_json::Value;

use crate::context::TimeWriter;

/// A value as `record show` and `record history` print it: as JSON, except that an exact time is written for
/// people, also as an item of a list.
pub fn shown_value(value: &Value, times: &TimeWriter) -> String {
    match value {
        Value::String(text) => match text.parse() {
            Ok(moment) => times.write(moment),
            Err(_) => value.to_string(),
        },
        Value::Array(items) => {
            let shown: Vec<String> = items.iter().map(|item| shown_value(item, times)).collect();
            format!("[{}]", shown.join(","))
        }
        other => other.to_string(),
    }
}

/// A field's value as `record show` prints it: by the field's kind, so only a datetime (or a list of them) is
/// written for people and a text holding a time stays quoted text; a field the type no longer has is JSON.
pub fn shown_field(value: &Value, kind: Option<&FieldKind>, times: &TimeWriter) -> String {
    if kind.is_some_and(holds_times) {
        shown_value(value, times)
    } else {
        value.to_string()
    }
}

fn holds_times(kind: &FieldKind) -> bool {
    match kind {
        FieldKind::Datetime => true,
        FieldKind::List(item) => **item == FieldKind::Datetime,
        _ => false,
    }
}

/// A built-in value's text; the due is a time, the others are names and stay as stored.
pub fn builtin_text(value: BuiltinValue, text: &str, times: &TimeWriter) -> String {
    match value {
        BuiltinValue::Due => times.write_stored(text),
        _ => text.to_owned(),
    }
}

/// A value in a column: a text without quotes, a list's items apart by commas, `-` for no value.
pub fn cell_text(value: &Value, times: &TimeWriter) -> String {
    match value {
        Value::Null => NO_VALUE.to_owned(),
        Value::String(text) => times.write_stored(text),
        Value::Array(items) => {
            let cells: Vec<String> = items.iter().map(|item| cell_text(item, times)).collect();
            cells.join(", ")
        }
        other => other.to_string(),
    }
}

pub const NO_VALUE: &str = "-";

#[cfg(test)]
mod tests;
