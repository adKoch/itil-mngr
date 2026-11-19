//! The text of a record's history: one `time  change` line per entry, every time written for people (REQ-003 §6).

use kernel::{BuiltinValue, LinkEvent, Record, RecordEvent};
use serde_json::Value;

use super::Entry;
use crate::commands::records::output::shown_value;
use crate::context::TimeWriter;

/// Describes entries with the times written by its `TimeWriter`.
pub struct Describer<'t> {
    pub times: &'t TimeWriter,
}

impl Describer<'_> {
    pub fn describe(&self, entry: &Entry) -> String {
        let change = match entry {
            Entry::Record(event) => self.describe_change(event),
            Entry::Link(event, target_key) => describe_link(event, target_key),
        };
        format!("{}  {change}", self.times.write_stored(entry.at()))
    }

    // One arm per event kind reads better than splitting the match (clean-code exception).
    fn describe_change(&self, event: &RecordEvent) -> String {
        match event {
            RecordEvent::Created { record } => describe_creation(record),
            RecordEvent::FieldChanged {
                field, from, to, ..
            } => self.describe_field_change(field, from.as_ref(), to.as_ref()),
            RecordEvent::Moved { from, to, .. } => format!("moved {from} -> {to}"),
            RecordEvent::FieldCleared {
                field,
                from,
                trait_key,
                ..
            } => {
                let from = self.shown(Some(from));
                format!("{field}: {from} -> (none), the trait {trait_key} was removed")
            }
            RecordEvent::TitleChanged { from, to, .. } => describe_text_change("title", from, to),
            RecordEvent::DescriptionChanged { from, to, .. } => {
                describe_text_change("description", from, to)
            }
            RecordEvent::Tagged { tag, .. } => format!("tagged {tag}"),
            RecordEvent::Untagged { tag, .. } => format!("untagged {tag}"),
            RecordEvent::BuiltinChanged {
                value, from, to, ..
            } => self.describe_builtin_change(*value, from.as_deref(), to.as_deref()),
        }
    }

    fn describe_field_change(
        &self,
        field: &str,
        from: Option<&Value>,
        to: Option<&Value>,
    ) -> String {
        format!("{field}: {} -> {}", self.shown(from), self.shown(to))
    }

    fn describe_builtin_change(
        &self,
        value: BuiltinValue,
        from: Option<&str>,
        to: Option<&str>,
    ) -> String {
        let shown = |text: Option<&str>| self.shown_builtin(value, text.unwrap_or_default());
        format!("{}: {} -> {}", value.name(), shown(from), shown(to))
    }

    /// A due that is an exact time is written for people; anything else is quoted like text, as before.
    fn shown_builtin(&self, value: BuiltinValue, text: &str) -> String {
        match (value, text.parse()) {
            (BuiltinValue::Due, Ok(moment)) => self.times.write(moment),
            _ => shown_text(text),
        }
    }

    fn shown(&self, value: Option<&Value>) -> String {
        value.map_or_else(
            || NO_VALUE.to_owned(),
            |value| shown_value(value, self.times),
        )
    }
}

fn describe_link(event: &LinkEvent, target_key: &str) -> String {
    match event {
        LinkEvent::LinkAdded { kind, .. } => format!("linked {kind} {target_key}"),
        LinkEvent::LinkRemoved { kind, .. } => format!("unlinked {kind} {target_key}"),
    }
}

fn describe_text_change(name: &str, from: &str, to: &str) -> String {
    format!("{name}: {} -> {}", shown_text(from), shown_text(to))
}

fn describe_creation(record: &Record) -> String {
    format!(
        "created {} \"{}\" in {}",
        record.key, record.title, record.state
    )
}

/// Text quoted like a field's text value; an empty one is shown as no value.
fn shown_text(text: &str) -> String {
    if text.is_empty() {
        return NO_VALUE.to_owned();
    }
    Value::from(text).to_string()
}

const NO_VALUE: &str = "(none)";

#[cfg(test)]
mod tests;
