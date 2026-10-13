//! `itil record related`: the open records that share a record's service, configuration item or scope (TSK-040).

use clap::Args as ClapArgs;
use serde_json::{Map, Value, json};
use storage::{SharedValue, SharingRecord};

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
    let related = opened.database.related_records(&args.record)?;
    context.print(&Related(related))
}

struct Related(Vec<SharingRecord>);

impl Report for Related {
    fn human(&self) -> String {
        if self.0.is_empty() {
            return "no related records".to_owned();
        }
        let width = self.0.iter().map(|found| found.record.key.len()).max();
        let rows: Vec<String> = self
            .0
            .iter()
            .map(|found| row(found, width.unwrap_or(0)))
            .collect();
        rows.join("\n")
    }

    fn json(&self) -> Value {
        Value::Array(self.0.iter().map(sharing_json).collect())
    }
}

/// `key  state  title  shares name=value, ...`, then `, linked` when a link joins the two already.
fn row(found: &SharingRecord, key_width: usize) -> String {
    let record = &found.record;
    let shared: Vec<String> = found.shared.iter().map(pair).collect();
    let linked = if found.linked { ", linked" } else { "" };
    format!(
        "{:key_width$}  {:<12}  {}  shares {}{linked}",
        record.key,
        record.state,
        record.title,
        shared.join(", ")
    )
}

fn pair(shared: &SharedValue) -> String {
    format!("{}={}", shared.name, shared.value)
}

fn sharing_json(found: &SharingRecord) -> Value {
    let shared: Map<String, Value> = found
        .shared
        .iter()
        .map(|value| (value.name.clone(), json!(value.value)))
        .collect();
    let record =
        serde_json::to_value(&found.record).expect("a record is made of strings and JSON values");
    json!({
        "key": found.record.key,
        "id": found.record.id,
        "record": record,
        "shared": shared,
        "linked": found.linked,
    })
}
