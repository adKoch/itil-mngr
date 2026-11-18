//! Records related to one record by what they share (REQ-002 §2.7): the open records with its service, its
//! configuration item or its scope, found in one `SELECT`, each marked when a link already joins the two.

use std::collections::BTreeSet;

use kernel::{Record, RecordType, StateCategory, TypeCatalog, TypeState};
use rusqlite::params_from_iter;
use rusqlite::types::Value;

use crate::definitions::load_definitions;
use crate::indexes::field_value_sql;
use crate::record_table::KEY_ORDER;
use crate::{Database, StorageError, link_table, record_table};

/// The fields of the pack's `service_context` trait that relate records; a type without them shares none.
const SHARED_FIELDS: [&str; 2] = ["service", "configuration_item"];
/// The built-in value that relates records, read from its column.
const SHARED_BUILTIN: &str = "scope";

/// One value two records hold alike: `name` is `service`, `configuration_item` or `scope`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SharedValue {
    pub name: String,
    pub value: String,
}

/// An open record that shares at least one value with the record asked about.
#[derive(Debug, Clone, PartialEq)]
pub struct SharingRecord {
    pub record: Record,
    /// In the order service, configuration item, scope.
    pub shared: Vec<SharedValue>,
    /// A link joins the two records, in either direction.
    pub linked: bool,
}

impl Database {
    /// The open records (state category new, active or waiting) other than the record itself that share its
    /// service, configuration item or scope, in key order. A record holding none of the three shares nothing.
    pub fn related_records(&self, key_or_id: &str) -> Result<Vec<SharingRecord>, StorageError> {
        let source = record_table::require(&self.connection, key_or_id)?;
        let values = values_of(&source);
        let catalog = load_definitions(&self.connection)?.catalog;
        let open = open_states(&catalog);
        if values.is_empty() || open.is_empty() {
            return Ok(Vec::new());
        }
        let selection = selection(&source.id, &values, &open);
        let parameters = params_from_iter(&selection.parameters);
        let found = record_table::selected(&self.connection, &selection.sql, parameters)?;
        let linked = linked_ids(self, &source.id)?;
        let sharing = |record: Record| SharingRecord {
            shared: shared_with(&record, &values),
            linked: linked.contains(&record.id),
            record,
        };
        Ok(found.into_iter().map(sharing).collect())
    }
}

/// The values of the record that relate others, by name; only text values (the pack's fields are text).
fn values_of(record: &Record) -> Vec<SharedValue> {
    let fields = SHARED_FIELDS.iter().filter_map(|name| {
        let value = record.fields.get(*name)?.as_str()?;
        Some(shared_value(name, value))
    });
    let scope = record
        .builtin
        .scope
        .as_deref()
        .map(|value| shared_value(SHARED_BUILTIN, value));
    fields.chain(scope).collect()
}

fn shared_value(name: &str, value: &str) -> SharedValue {
    SharedValue {
        name: name.to_owned(),
        value: value.to_owned(),
    }
}

/// The values of `values` that the record holds too.
fn shared_with(record: &Record, values: &[SharedValue]) -> Vec<SharedValue> {
    let held = values_of(record);
    values
        .iter()
        .filter(|value| held.contains(value))
        .cloned()
        .collect()
}

/// Every state, with its type, whose category is not done or cancelled.
fn open_states(catalog: &TypeCatalog) -> Vec<TypeState> {
    catalog.types().iter().flat_map(open_states_of).collect()
}

fn open_states_of(record_type: &RecordType) -> impl Iterator<Item = TypeState> + '_ {
    let categories = record_type.workflow.categories.iter();
    let open = categories.filter(|(_, category)| {
        !matches!(category, StateCategory::Done | StateCategory::Cancelled)
    });
    open.map(|(state, _)| TypeState {
        type_key: record_type.key.clone(),
        state: state.clone(),
    })
}

/// What follows `FROM records`, with the values its `?` stand for, in order.
struct Selection {
    sql: String,
    parameters: Vec<Value>,
}

/// The record is another one, in an open state, holding any of the values; every value is bound.
fn selection(source_id: &str, values: &[SharedValue], open: &[TypeState]) -> Selection {
    let rows = vec!["(?, ?)"; open.len()].join(", ");
    let tests: Vec<String> = values
        .iter()
        .map(|value| format!("{} = ?", column_of(&value.name)))
        .collect();
    let sql = format!(
        "WHERE id != ? AND (type, state) IN (VALUES {rows}) AND ({}) ORDER BY {KEY_ORDER}",
        tests.join(" OR ")
    );
    let pairs = open.iter().flat_map(|pair| [&pair.type_key, &pair.state]);
    let texts = std::iter::once(source_id)
        .chain(pairs.map(String::as_str))
        .chain(values.iter().map(|value| value.value.as_str()));
    let parameters = texts.map(|text| Value::Text(text.to_owned())).collect();
    Selection { sql, parameters }
}

/// The scope's column, so its index is used, or the field's path as its index has it.
fn column_of(name: &str) -> String {
    if name == SHARED_BUILTIN {
        return SHARED_BUILTIN.to_owned();
    }
    field_value_sql(name)
}

/// The ids of the records a link joins to the record, either way.
fn linked_ids(database: &Database, record_id: &str) -> Result<BTreeSet<String>, StorageError> {
    let connection = &database.connection;
    let outgoing = link_table::outgoing(connection, record_id)?;
    let incoming = link_table::incoming(connection, record_id)?;
    let targets = outgoing.into_iter().map(|link| link.target);
    let sources = incoming.into_iter().map(|link| link.source);
    Ok(targets.chain(sources).collect())
}
