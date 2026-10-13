//! How records are printed: a line after a change, the details of one record, and a list.

use kernel::Record;
use serde_json::{Value, json};

use crate::report::Report;

/// The answer of a command that created or changed a record: one line, and the record in JSON.
pub struct RecordSaved {
    pub record: Record,
    pub line: String,
}

impl Report for RecordSaved {
    fn human(&self) -> String {
        self.line.clone()
    }

    fn json(&self) -> Value {
        record_object(&self.record)
    }
}

pub struct RecordDetails(pub Record);

impl Report for RecordDetails {
    fn human(&self) -> String {
        let record = &self.0;
        let mut lines = vec![
            format!("{}  {}", record.key, record.title),
            format!("type: {}", record.type_key),
            format!("state: {}", record.state),
            format!("created: {}", record.created_at),
            format!("updated: {}", record.updated_at),
        ];
        if !record.tags.is_empty() {
            lines.push(format!("tags: {}", record.tags.join(", ")));
        }
        if !record.description.is_empty() {
            lines.push(format!("description: {}", record.description));
        }
        lines.extend(value_lines(record));
        lines.join("\n")
    }

    fn json(&self) -> Value {
        record_object(&self.0)
    }
}

/// The built-in values held, then the fields, one `name: value` line each.
fn value_lines(record: &Record) -> impl Iterator<Item = String> + '_ {
    let builtin = record
        .builtin
        .held()
        .map(|(value, text)| format!("{}: {text}", value.name()));
    let fields = record
        .fields
        .iter()
        .map(|(name, value)| format!("{name}: {value}"));
    builtin.chain(fields)
}

pub struct RecordList(pub Vec<Record>);

impl Report for RecordList {
    fn human(&self) -> String {
        if self.0.is_empty() {
            return "no records".to_owned();
        }
        record_rows(&self.0).join("\n")
    }

    fn json(&self) -> Value {
        Value::Array(self.0.iter().map(record_json).collect())
    }
}

/// One `key  state  title` line per record, the keys padded to the longest; `itil status` prints the same lines.
pub fn record_rows(records: &[Record]) -> Vec<String> {
    let width = records
        .iter()
        .map(|record| record.key.len())
        .max()
        .unwrap_or(0);
    records.iter().map(|record| row(record, width)).collect()
}

fn row(record: &Record, key_width: usize) -> String {
    format!(
        "{:key_width$}  {:<12}  {}",
        record.key, record.state, record.title
    )
}

fn record_object(record: &Record) -> Value {
    json!({ "id": record.id, "key": record.key, "record": record_json(record) })
}

fn record_json(record: &Record) -> Value {
    serde_json::to_value(record).expect("a record is made of strings and JSON values")
}
