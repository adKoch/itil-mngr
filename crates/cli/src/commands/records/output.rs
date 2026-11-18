//! How records are printed: a line after a change, the details of one record, and a list.

use kernel::{Operand, Record};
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
        record_rows(&self.0, &[]).join("\n")
    }

    fn json(&self) -> Value {
        Value::Array(self.0.iter().map(record_json).collect())
    }
}

/// One `key  state  columns…  title` line per record: a view's columns between the state and the title, each
/// padded to its longest value, so the title stays last however long it is; `itil status` prints the same lines.
pub fn record_rows(records: &[Record], columns: &[Operand]) -> Vec<String> {
    let key_width = widest(records.iter().map(|record| record.key.chars().count()));
    let cells: Vec<Vec<String>> = records
        .iter()
        .map(|record| column_texts(record, columns))
        .collect();
    let widths: Vec<usize> = (0..columns.len())
        .map(|column| widest(cells.iter().map(|row| row[column].chars().count())))
        .collect();
    let rows = records.iter().zip(&cells);
    rows.map(|(record, cells)| row(record, key_width, &padded(cells, &widths)))
        .collect()
}

fn widest(widths: impl Iterator<Item = usize>) -> usize {
    widths.max().unwrap_or(0)
}

fn column_texts(record: &Record, columns: &[Operand]) -> Vec<String> {
    columns
        .iter()
        .map(|column| column_text(record, column))
        .collect()
}

/// The value as a person reads it: a text without quotes, a list's items apart by commas, `-` for no value.
fn column_text(record: &Record, column: &Operand) -> String {
    let text = match column {
        Operand::Field(name) => record.fields.get(name).map(value_text),
        Operand::Builtin(value) => record.builtin.get(*value).map(str::to_owned),
        Operand::Created => Some(record.created_at.clone()),
        Operand::Updated => Some(record.updated_at.clone()),
    };
    text.unwrap_or_else(|| NO_VALUE.to_owned())
}

const NO_VALUE: &str = "-";

fn value_text(value: &Value) -> String {
    match value {
        Value::Null => NO_VALUE.to_owned(),
        Value::String(text) => text.clone(),
        Value::Array(items) => items.iter().map(value_text).collect::<Vec<_>>().join(", "),
        other => other.to_string(),
    }
}

fn padded(cells: &[String], widths: &[usize]) -> String {
    cells
        .iter()
        .zip(widths)
        .map(|(cell, &width)| format!("{cell:width$}  "))
        .collect()
}

fn row(record: &Record, key_width: usize, columns: &str) -> String {
    format!(
        "{:key_width$}  {:<12}  {columns}{}",
        record.key, record.state, record.title
    )
}

fn record_object(record: &Record) -> Value {
    json!({ "id": record.id, "key": record.key, "record": record_json(record) })
}

fn record_json(record: &Record) -> Value {
    serde_json::to_value(record).expect("a record is made of strings and JSON values")
}
