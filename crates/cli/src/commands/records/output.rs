//! How records are printed: a line after a change, the details of one record, and a list. Text output writes
//! every time for people (`people.rs`); JSON gives the stored values.

mod people;

use kernel::{FieldDefinition, FieldKind, Operand, Record};
use serde_json::{Value, json};

use self::people::{NO_VALUE, builtin_text, cell_text, shown_field};
use crate::context::TimeWriter;
use crate::report::Report;

pub(super) use self::people::shown_value;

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

/// One record, its type's fields (their kinds say which values are times) and how to write a time.
pub struct RecordDetails {
    pub record: Record,
    pub fields: Vec<FieldDefinition>,
    pub times: TimeWriter,
}

impl Report for RecordDetails {
    fn human(&self) -> String {
        let (record, times) = (&self.record, &self.times);
        let mut lines = vec![
            format!("{}  {}", record.key, record.title),
            format!("type: {}", record.type_key),
            format!("state: {}", record.state),
            format!("created: {}", times.write_stored(&record.created_at)),
            format!("updated: {}", times.write_stored(&record.updated_at)),
        ];
        if !record.tags.is_empty() {
            lines.push(format!("tags: {}", record.tags.join(", ")));
        }
        if !record.description.is_empty() {
            lines.push(format!("description: {}", record.description));
        }
        lines.extend(self.value_lines());
        lines.join("\n")
    }

    fn json(&self) -> Value {
        record_object(&self.record)
    }
}

impl RecordDetails {
    /// The built-in values held, then the fields, one `name: value` line each.
    fn value_lines(&self) -> impl Iterator<Item = String> + '_ {
        let times = &self.times;
        let builtin = self.record.builtin.held().map(move |(value, text)| {
            format!("{}: {}", value.name(), builtin_text(value, text, times))
        });
        let fields = self.record.fields.iter();
        let fields = fields.map(move |(name, value)| {
            format!("{name}: {}", shown_field(value, self.kind_of(name), times))
        });
        builtin.chain(fields)
    }

    fn kind_of(&self, name: &str) -> Option<&FieldKind> {
        let field = self.fields.iter().find(|field| field.name == name);
        field.map(|field| &field.kind)
    }
}

pub struct RecordList(pub Vec<Record>);

impl Report for RecordList {
    fn human(&self) -> String {
        if self.0.is_empty() {
            return "no records".to_owned();
        }
        let no_columns = vec![Vec::new(); self.0.len()];
        rows_with_cells(&self.0, &no_columns).join("\n")
    }

    fn json(&self) -> Value {
        Value::Array(self.0.iter().map(record_json).collect())
    }
}

/// One `key  state  columns…  title` line per record: a view's columns between the state and the title, each
/// padded to its longest value, so the title stays last however long it is; `itil status` prints the same lines.
/// A time in a column is written by `times`.
pub fn record_rows(records: &[Record], columns: &[Operand], times: &TimeWriter) -> Vec<String> {
    let cells: Vec<Vec<String>> = records
        .iter()
        .map(|record| column_texts(record, columns, times))
        .collect();
    rows_with_cells(records, &cells)
}

/// The rows, each record's cells in the columns between its state and its title.
fn rows_with_cells(records: &[Record], cells: &[Vec<String>]) -> Vec<String> {
    let key_width = widest(records.iter().map(|record| record.key.chars().count()));
    let column_count = cells.first().map_or(0, Vec::len);
    let widths: Vec<usize> = (0..column_count)
        .map(|column| widest(cells.iter().map(|row| row[column].chars().count())))
        .collect();
    let rows = records.iter().zip(cells);
    rows.map(|(record, cells)| row(record, key_width, &padded(cells, &widths)))
        .collect()
}

fn widest(widths: impl Iterator<Item = usize>) -> usize {
    widths.max().unwrap_or(0)
}

fn column_texts(record: &Record, columns: &[Operand], times: &TimeWriter) -> Vec<String> {
    columns
        .iter()
        .map(|column| column_text(record, column, times))
        .collect()
}

/// The value as a person reads it (`cell_text`), `-` for no value.
fn column_text(record: &Record, column: &Operand, times: &TimeWriter) -> String {
    let text = match column {
        Operand::Field(name) => record.fields.get(name).map(|value| cell_text(value, times)),
        Operand::Builtin(value) => record
            .builtin
            .get(*value)
            .map(|text| builtin_text(*value, text, times)),
        Operand::Created => Some(times.write_stored(&record.created_at)),
        Operand::Updated => Some(times.write_stored(&record.updated_at)),
    };
    text.unwrap_or_else(|| NO_VALUE.to_owned())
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
