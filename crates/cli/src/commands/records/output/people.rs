//! Values as people read them: every stored time written in the people's form (`19.11.2026 09:00`, REQ-003 §6)
//! by the context's `TimeWriter`; the JSON output keeps the stored values.

use kernel::BuiltinValue;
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
