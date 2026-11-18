//! The records a write's window is compared with, found in one query: the other records of the types using the
//! rule's trait, in an open state, with the same key values. The key fields are read with the indexes'
//! expression, so an index on a key field (`indexes.rs`) serves it instead of reading the types' records.

use kernel::{ExclusiveWindow, Record, RecordType, TypeCatalog};
use rusqlite::Connection;
use rusqlite::types::Value as SqlValue;
use serde_json::Value;

use super::{Rules, is_open_state};
use crate::{StorageError, indexes, record_table};

/// A rule and the key of the trait declaring it.
pub(super) type TraitRule<'a> = (&'a str, &'a ExclusiveWindow);

impl Rules<'_> {
    /// Found broadly (any open state of any of the types); the kernel decides which of them conflict.
    pub(super) fn candidates(
        &self,
        connection: &Connection,
        (trait_key, rule): TraitRule,
        record: &Record,
    ) -> Result<Vec<Record>, StorageError> {
        let Some(selection) = self.selection((trait_key, rule), record) else {
            return Ok(Vec::new());
        };
        let parameters = rusqlite::params_from_iter(selection.parameters);
        record_table::selected(connection, &selection.sql, parameters)
    }

    /// `None` when the record lacks a key value, so it holds no window and nothing needs reading.
    pub(super) fn selection(
        &self,
        (trait_key, rule): TraitRule,
        record: &Record,
    ) -> Option<Selection> {
        let key = key_values(rule, record)?;
        let types = types_using(self.catalog, trait_key);
        let mut selection = Selection::excluding(&record.id);
        selection.within(
            "type",
            types.iter().map(|record_type| record_type.key.clone()),
        );
        selection.within("state", open_states(&types).into_iter());
        for (field, value) in rule.on.iter().zip(key) {
            selection.equal(&indexes::field_value_sql(field), value);
        }
        Some(selection)
    }
}

fn types_using<'a>(catalog: &'a TypeCatalog, trait_key: &str) -> Vec<&'a RecordType> {
    let types = catalog.types().iter();
    types
        .filter(|record_type| record_type.uses_trait(trait_key))
        .collect()
}

/// The record's key values as SQL compares them, or `None` when one is missing: such a record holds no window.
fn key_values(rule: &ExclusiveWindow, record: &Record) -> Option<Vec<SqlValue>> {
    let value = |field: &String| record.fields.get(field).and_then(sql_value);
    rule.on.iter().map(value).collect()
}

/// What `json_extract` gives for the value: text, a number, 1 or 0 for a bool, compact JSON text for an array or
/// object. The kernel compares the candidates' values again, so the query only has to find them all.
fn sql_value(value: &Value) -> Option<SqlValue> {
    match value {
        Value::Null => None,
        Value::Bool(flag) => Some(SqlValue::Integer(i64::from(*flag))),
        Value::Number(number) => Some(match number.as_i64() {
            Some(integer) => SqlValue::Integer(integer),
            None => SqlValue::Real(number.as_f64().unwrap_or(f64::NAN)),
        }),
        Value::String(text) => Some(SqlValue::Text(text.clone())),
        Value::Array(_) | Value::Object(_) => Some(SqlValue::Text(value.to_string())),
    }
}

/// Every state that is open in one of the types; a type's own states are told apart by the kernel.
fn open_states(types: &[&RecordType]) -> Vec<String> {
    let mut states: Vec<String> = types
        .iter()
        .flat_map(|record_type| {
            let states = record_type.workflow.states.iter();
            states.filter(|state| is_open_state(record_type, state))
        })
        .cloned()
        .collect();
    states.sort();
    states.dedup();
    states
}

/// The `WHERE` clause of the query, every value bound.
pub(super) struct Selection {
    pub(super) sql: String,
    pub(super) parameters: Vec<SqlValue>,
}

impl Selection {
    fn excluding(id: &str) -> Self {
        Selection {
            sql: "WHERE id <> ?1".to_owned(),
            parameters: vec![SqlValue::Text(id.to_owned())],
        }
    }

    /// An empty list selects nothing, as `IN ()` does in SQLite.
    fn within(&mut self, column: &str, values: impl Iterator<Item = String>) {
        let placeholders: Vec<String> = values
            .map(|value| self.bind(SqlValue::Text(value)))
            .collect();
        let list = placeholders.join(", ");
        self.sql.push_str(&format!(" AND {column} IN ({list})"));
    }

    fn equal(&mut self, expression: &str, value: SqlValue) {
        let placeholder = self.bind(value);
        self.sql
            .push_str(&format!(" AND {expression} = {placeholder}"));
    }

    fn bind(&mut self, value: SqlValue) -> String {
        self.parameters.push(value);
        format!("?{}", self.parameters.len())
    }
}
