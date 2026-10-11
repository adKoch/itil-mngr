mod support;

use kernel::{NewRecord, RecordType, Workflow};
use serde_json::json;
use storage::{Database, StorageError};
use support::*;
use tempfile::TempDir;

/// Incidents INC-1 and INC-2, changes CHG-1 and CHG-3: a refused change took no number, and number 2 was taken
/// without a record, so the changes have a gap.
fn database_with_incidents_and_changes(folder: &TempDir) -> Database {
    let mut database = database_with_change_type(folder);
    let incident = RecordType::new("incident", "Incident", "INC", Workflow::chain(&["new"]));
    database.add_type(incident, T0).unwrap();
    create_incident(&mut database, "First incident");
    create_change(&mut database, "First change");
    let refused = NewRecord::new("", 0, "Refused").with_field("colour", json!("red"));
    assert!(database.create_record("change", refused, T0).is_err());
    database.take_next_number("change").unwrap();
    create_incident(&mut database, "Second incident");
    create_change(&mut database, "Third change");
    database
}

fn create_incident(database: &mut Database, title: &str) {
    let draft = NewRecord::new("", 0, title);
    database.create_record("incident", draft, T0).unwrap();
}

fn keys(records: &[kernel::Record]) -> Vec<&str> {
    records.iter().map(|record| record.key.as_str()).collect()
}

#[test]
fn the_records_of_a_type_are_listed_in_key_order_across_a_gap() {
    let folder = TempDir::new().unwrap();
    let database = database_with_incidents_and_changes(&folder);

    let changes = database.records_of_type("change").unwrap();

    assert_eq!(keys(&changes), ["CHG-1", "CHG-3"]);
}

#[test]
fn all_records_are_listed_in_key_order() {
    let folder = TempDir::new().unwrap();
    let database = database_with_incidents_and_changes(&folder);

    let records = database.all_records().unwrap();

    assert_eq!(keys(&records), ["CHG-1", "CHG-3", "INC-1", "INC-2"]);
}

#[test]
fn numbers_are_ordered_as_numbers_not_as_text() {
    let folder = TempDir::new().unwrap();
    let mut database = database_with_change_type(&folder);
    (1..=10).for_each(|number| {
        create_change(&mut database, &format!("Change {number}"));
    });

    let records = database.all_records().unwrap();

    assert_eq!(keys(&records)[8..], ["CHG-9", "CHG-10"]);
}

#[test]
fn listing_an_unknown_type_is_refused_naming_it() {
    let folder = TempDir::new().unwrap();
    let database = database_with_change_type(&folder);

    let refusal = database.records_of_type("nope");

    assert!(matches!(refusal, Err(StorageError::UnknownType(name)) if name == "nope"));
}
