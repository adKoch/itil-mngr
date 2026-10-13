use clap::Args as ClapArgs;
use kernel::{LinkEvent, Record, RecordEvent};
use serde::Serialize;
use serde_json::{Value, json};
use storage::{Database, StorageError};

use crate::context::Context;
use crate::failure::Failure;
use crate::report::Report;

#[derive(ClapArgs)]
pub struct Args {
    /// The record's key (CHG-1) or id
    record: String,
}

pub fn run(args: Args, context: &Context) -> Result<(), Failure> {
    let opened = context.open_database()?;
    let history = history_of(&opened.database, &args.record)?;
    context.print(&History(history))
}

/// One line of a record's history: a change of the record itself or of a link it starts.
enum Entry {
    Record(RecordEvent),
    /// The link event, with the key of the record the link points to.
    Link(LinkEvent, String),
}

impl Entry {
    fn at(&self) -> &str {
        match self {
            Entry::Record(event) => event.at(),
            Entry::Link(event, _) => event.at(),
        }
    }

    fn kind(&self) -> &'static str {
        match self {
            Entry::Record(event) => event.kind(),
            Entry::Link(event, _) => event.kind(),
        }
    }
}

/// The record's own events and its link events, oldest first; on equal times the record's events come first.
fn history_of(database: &Database, record: &str) -> Result<Vec<Entry>, StorageError> {
    let mut entries: Vec<Entry> = database
        .events_of(record)?
        .into_iter()
        .map(Entry::Record)
        .collect();
    for event in database.link_events_of(record)? {
        let target_key = database.record(link_target(&event))?.key;
        entries.push(Entry::Link(event, target_key));
    }
    entries.sort_by_key(|entry| moment(entry.at()));
    Ok(entries)
}

fn link_target(event: &LinkEvent) -> &str {
    match event {
        LinkEvent::LinkAdded { target, .. } | LinkEvent::LinkRemoved { target, .. } => target,
    }
}

/// Times as text don't sort ("…:00Z" comes after "…:00.5Z"), so they are compared as timestamps; an unreadable
/// one sorts first, by its text.
fn moment(at: &str) -> (Option<jiff::Timestamp>, String) {
    match at.parse::<jiff::Timestamp>() {
        Ok(time) => (Some(time), String::new()),
        Err(_) => (None, at.to_owned()),
    }
}

struct History(Vec<Entry>);

impl Report for History {
    fn human(&self) -> String {
        let lines: Vec<String> = self.0.iter().map(describe).collect();
        lines.join("\n")
    }

    fn json(&self) -> Value {
        Value::Array(self.0.iter().map(entry_json).collect())
    }
}

fn entry_json(entry: &Entry) -> Value {
    let details = match entry {
        Entry::Record(event) => details_of(event),
        Entry::Link(event, target_key) => {
            let mut details = details_of(event);
            details["target_key"] = json!(target_key);
            details
        }
    };
    json!({ "at": entry.at(), "kind": entry.kind(), "event": details })
}

fn details_of(event: &impl Serialize) -> Value {
    serde_json::to_value(event).expect("an event is made of strings and JSON values")
}

fn describe(entry: &Entry) -> String {
    let change = match entry {
        Entry::Record(event) => describe_change(event),
        Entry::Link(event, target_key) => describe_link(event, target_key),
    };
    format!("{}  {change}", entry.at())
}

fn describe_link(event: &LinkEvent, target_key: &str) -> String {
    match event {
        LinkEvent::LinkAdded { kind, .. } => format!("linked {kind} {target_key}"),
        LinkEvent::LinkRemoved { kind, .. } => format!("unlinked {kind} {target_key}"),
    }
}

// One arm per event kind reads better than splitting the match (clean-code exception).
fn describe_change(event: &RecordEvent) -> String {
    match event {
        RecordEvent::Created { record } => describe_creation(record),
        RecordEvent::FieldChanged {
            field, from, to, ..
        } => describe_field_change(field, from.as_ref(), to.as_ref()),
        RecordEvent::Moved { from, to, .. } => format!("moved {from} -> {to}"),
        RecordEvent::FieldCleared {
            field,
            from,
            trait_key,
            ..
        } => format!("{field}: {from} -> (none), the trait {trait_key} was removed"),
        RecordEvent::TitleChanged { from, to, .. } => describe_text_change("title", from, to),
        RecordEvent::DescriptionChanged { from, to, .. } => {
            describe_text_change("description", from, to)
        }
        RecordEvent::Tagged { tag, .. } => format!("tagged {tag}"),
        RecordEvent::Untagged { tag, .. } => format!("untagged {tag}"),
        RecordEvent::BuiltinChanged {
            value, from, to, ..
        } => describe_builtin_change(value.name(), from.as_deref(), to.as_deref()),
    }
}

fn describe_field_change(field: &str, from: Option<&Value>, to: Option<&Value>) -> String {
    format!("{field}: {} -> {}", shown(from), shown(to))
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

fn describe_builtin_change(name: &str, from: Option<&str>, to: Option<&str>) -> String {
    format!(
        "{name}: {} -> {}",
        shown_text(from.unwrap_or_default()),
        shown_text(to.unwrap_or_default())
    )
}

fn shown(value: Option<&Value>) -> String {
    value.map_or_else(|| "(none)".to_owned(), Value::to_string)
}

/// Text quoted like a field's text value; an empty one is shown as no value.
fn shown_text(text: &str) -> String {
    let value = (!text.is_empty()).then(|| Value::from(text));
    shown(value.as_ref())
}

#[cfg(test)]
mod tests;
