//! How indexes are printed: the list, and the field just indexed or no longer indexed.

use serde_json::{Value, json};
use storage::IndexedValue;

use crate::report::Report;

pub struct IndexList {
    indexes: Vec<IndexedValue>,
}

impl IndexList {
    pub fn new(indexes: Vec<IndexedValue>) -> Self {
        Self { indexes }
    }
}

impl Report for IndexList {
    /// One line per value: its name and whether the schema or a request indexed it.
    fn human(&self) -> String {
        let lines: Vec<String> = self
            .indexes
            .iter()
            .map(|value| match value {
                IndexedValue::Builtin(builtin) => format!("{}  built-in", builtin.name()),
                IndexedValue::Field(field) => format!("{field}  field"),
            })
            .collect();
        lines.join("\n")
    }

    fn json(&self) -> Value {
        let indexes: Vec<Value> = self.indexes.iter().map(index_json).collect();
        json!({ "indexes": indexes })
    }
}

fn index_json(value: &IndexedValue) -> Value {
    match value {
        IndexedValue::Builtin(builtin) => json!({ "name": builtin.name(), "builtin": true }),
        IndexedValue::Field(field) => json!({ "name": field, "builtin": false }),
    }
}

pub struct IndexChanged {
    field: String,
    added: bool,
}

impl IndexChanged {
    pub fn added(field: &str) -> Self {
        let added = true;
        Self {
            field: field.to_owned(),
            added,
        }
    }

    pub fn removed(field: &str) -> Self {
        let added = false;
        Self {
            field: field.to_owned(),
            added,
        }
    }
}

impl Report for IndexChanged {
    fn human(&self) -> String {
        match self.added {
            true => format!("indexed field {}", self.field),
            false => format!("removed the index on field {}", self.field),
        }
    }

    /// `{"indexed": <field>}` or `{"removed": <field>}`.
    fn json(&self) -> Value {
        match self.added {
            true => json!({ "indexed": self.field }),
            false => json!({ "removed": self.field }),
        }
    }
}
