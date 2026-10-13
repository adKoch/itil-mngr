//! Indexes on request: kept after reopening, refused for an unknown or indexed field, removed, built-ins listed.

mod support;

use kernel::{BuiltinValue, Operand, Query, Test};
use serde_json::json;
use storage::{IndexError, IndexedValue};
use support::*;
use tempfile::TempDir;

fn builtins() -> Vec<IndexedValue> {
    BuiltinValue::ALL.map(IndexedValue::Builtin).to_vec()
}

fn field(name: &str) -> IndexedValue {
    IndexedValue::Field(name.to_owned())
}

#[test]
fn the_built_in_columns_are_indexed_without_a_request() {
    let folder = TempDir::new().unwrap();

    let indexes = open(&folder).indexes().unwrap();

    assert_eq!(indexes, builtins());
}

#[test]
fn a_field_of_a_custom_trait_is_indexed_and_kept_after_reopening() {
    let folder = TempDir::new().unwrap();
    let mut database = database_with_change_type(&folder);

    database.add_index("vendor_name").unwrap();
    database.add_index("summary").unwrap();
    drop(database);

    let expected = [builtins(), vec![field("summary"), field("vendor_name")]].concat();
    assert_eq!(open(&folder).indexes().unwrap(), expected);
}

#[test]
fn an_unknown_field_is_refused_naming_it() {
    let folder = TempDir::new().unwrap();
    let mut database = database_with_change_type(&folder);

    let error = database.add_index("vendr_name").unwrap_err();

    assert!(matches!(&error, IndexError::UnknownField(name) if name == "vendr_name"));
    assert_eq!(error.to_string(), "no type has a field \"vendr_name\"");
    assert_eq!(database.indexes().unwrap(), builtins());
}

#[test]
fn an_indexed_field_or_built_in_value_is_refused_as_indexed() {
    let folder = TempDir::new().unwrap();
    let mut database = database_with_change_type(&folder);
    database.add_index("vendor_name").unwrap();

    let again = database.add_index("vendor_name").unwrap_err();
    let builtin = database.add_index("assignee").unwrap_err();

    assert_eq!(again.to_string(), "\"vendor_name\" is already indexed");
    assert_eq!(builtin.to_string(), "\"assignee\" is already indexed");
}

#[test]
fn a_removed_index_is_gone_and_queries_on_the_field_still_work() {
    let folder = TempDir::new().unwrap();
    let mut database = database_with_change_type(&folder);
    let acme = create_change_with_vendor(&mut database, "Upgrade").key;
    create_change(&mut database, "Patch");
    database.add_index("vendor_name").unwrap();

    database.remove_index("vendor_name").unwrap();

    assert_eq!(database.indexes().unwrap(), builtins());
    let query = Query::new().with(Operand::field("vendor_name"), Test::Eq(json!("Acme")));
    let found = database.query_records(&query).unwrap();
    assert_eq!(
        found
            .into_iter()
            .map(|record| record.key)
            .collect::<Vec<_>>(),
        [acme]
    );
}

#[test]
fn removing_what_is_not_indexed_or_built_in_is_refused_naming_it() {
    let folder = TempDir::new().unwrap();
    let mut database = database_with_change_type(&folder);

    let unindexed = database.remove_index("summary").unwrap_err();
    let builtin = database.remove_index("due").unwrap_err();

    assert_eq!(unindexed.to_string(), "\"summary\" is not indexed");
    assert_eq!(
        builtin.to_string(),
        "\"due\" is a built-in value; its index cannot be removed"
    );
    assert_eq!(database.indexes().unwrap(), builtins());
}
