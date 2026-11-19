mod lines;

use clap::Args as ClapArgs;
use kernel::{LinkEvent, RecordEvent};
use serde::Serialize;
use serde_json::{Value, json};
use storage::{Database, StorageError};

use self::lines::Describer;
use crate::context::{Context, TimeWriter};
use crate::failure::Failure;
use crate::report::Report;

#[derive(ClapArgs)]
pub struct Args {
    /// The record's key (CHG-1) or id
    record: String,
}

pub fn run(args: Args, context: &Context) -> Result<(), Failure> {
    let opened = context.open_database()?;
    let entries = history_of(&opened.database, &args.record)?;
    let times = context.time_writer();
    context.print(&History { entries, times })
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

struct History {
    entries: Vec<Entry>,
    times: TimeWriter,
}

impl Report for History {
    fn human(&self) -> String {
        let describer = Describer { times: &self.times };
        let lines: Vec<String> = self
            .entries
            .iter()
            .map(|entry| describer.describe(entry))
            .collect();
        lines.join("\n")
    }

    fn json(&self) -> Value {
        Value::Array(self.entries.iter().map(entry_json).collect())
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

#[cfg(test)]
mod tests;
