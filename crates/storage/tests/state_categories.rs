//! TSK-030: a type stored by 0.1 has no state categories; it loads with categories derived from its workflow.

mod support;

use kernel::{NewRecord, StateCategory};
use rusqlite::Connection;
use storage::Database;
use support::*;
use tempfile::TempDir;

/// The pack's incident as 0.1 stored it: a workflow without `categories`.
const INCIDENT_FROM_0_1: &str = r#"{"key":"incident","name":"Incident","prefix":"INC",
  "trait_keys":[],"own_fields":[],"required_on":{},
  "workflow":{"states":["new","in_progress","on_hold","resolved","closed","cancelled"],
    "transitions":[{"from":"new","to":"in_progress"},{"from":"in_progress","to":"on_hold"},
      {"from":"on_hold","to":"in_progress"},{"from":"on_hold","to":"resolved"},
      {"from":"in_progress","to":"resolved"},{"from":"resolved","to":"in_progress"},
      {"from":"resolved","to":"closed"},{"from":"new","to":"cancelled"},
      {"from":"in_progress","to":"cancelled"},{"from":"on_hold","to":"cancelled"},
      {"from":"resolved","to":"cancelled"}]}}"#;

/// A database file whose types table holds the incident the way 0.1 wrote it.
fn database_from_0_1(folder: &TempDir) -> Database {
    let path = folder.path().join("itil.db");
    drop(Database::open(&path).unwrap());
    let connection = Connection::open(&path).unwrap();
    let insert = "INSERT INTO types (name, definition) VALUES ('incident', ?1)";
    connection.execute(insert, [INCIDENT_FROM_0_1]).unwrap();
    drop(connection);
    Database::open(&path).unwrap()
}

#[test]
fn a_type_stored_by_0_1_loads_with_categories_from_its_workflow() {
    let folder = TempDir::new().unwrap();
    let database = database_from_0_1(&folder);

    let catalog = database.type_catalog().unwrap();

    let workflow = &catalog.get("incident").unwrap().workflow;
    let category = |state| workflow.category_of(state).unwrap();
    assert_eq!(category("new"), StateCategory::New);
    assert_eq!(category("in_progress"), StateCategory::Active);
    assert_eq!(category("on_hold"), StateCategory::Active);
    assert_eq!(category("resolved"), StateCategory::Active);
    assert_eq!(category("closed"), StateCategory::Done);
    assert_eq!(category("cancelled"), StateCategory::Cancelled);
}

#[test]
fn records_of_a_type_stored_by_0_1_are_still_created() {
    let folder = TempDir::new().unwrap();
    let mut database = database_from_0_1(&folder);

    let created = database.create_record("incident", NewRecord::new("", 0, "Mail down"), T0);

    assert_eq!(created.unwrap().state, "new");
}

#[test]
fn a_type_added_now_reads_back_the_categories_it_was_given() {
    let folder = TempDir::new().unwrap();
    let mut database = open(&folder);
    let mut change = change_type();
    change.workflow = change
        .workflow
        .with_category("assess", StateCategory::Waiting);
    database.add_trait(vendor_trait(), T0).unwrap();
    database.add_type(change.clone(), T0).unwrap();

    let stored = database.type_catalog().unwrap();

    assert_eq!(stored.get("change"), Some(&change));
}
