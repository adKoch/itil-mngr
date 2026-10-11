use clap::Args as ClapArgs;
use kernel::RecordEvent;
use serde_json::{Value, json};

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
    let events = opened.database.events_of(&args.record)?;
    context.print(&EventList(events))
}

struct EventList(Vec<RecordEvent>);

impl Report for EventList {
    fn human(&self) -> String {
        let lines: Vec<String> = self.0.iter().map(describe).collect();
        lines.join("\n")
    }

    fn json(&self) -> Value {
        Value::Array(self.0.iter().map(event_json).collect())
    }
}

fn event_json(event: &RecordEvent) -> Value {
    let details = serde_json::to_value(event).expect("an event is made of strings and JSON values");
    json!({ "at": event.at(), "kind": event.kind(), "event": details })
}

fn describe(event: &RecordEvent) -> String {
    format!("{}  {}", event.at(), describe_change(event))
}

fn describe_change(event: &RecordEvent) -> String {
    match event {
        RecordEvent::Created { record } => {
            format!(
                "created {} \"{}\" in {}",
                record.key, record.title, record.state
            )
        }
        RecordEvent::FieldChanged {
            field, from, to, ..
        } => format!(
            "{field}: {} -> {}",
            shown(from.as_ref()),
            shown(to.as_ref())
        ),
        RecordEvent::Moved { from, to, .. } => format!("moved {from} -> {to}"),
        RecordEvent::FieldCleared {
            field,
            from,
            trait_key,
            ..
        } => format!("{field}: {from} -> (none), the trait {trait_key} was removed"),
    }
}

fn shown(value: Option<&Value>) -> String {
    value.map_or_else(|| "(none)".to_owned(), Value::to_string)
}
