mod support;

use kernel::NewRecord;
use serde_json::json;
use support::*;
use tempfile::TempDir;

#[test]
fn traits_types_and_records_read_back_equal_after_reopening() {
    let folder = TempDir::new().unwrap();
    let mut database = database_with_change_type(&folder);
    let draft = NewRecord::new("", 0, "Upgrade").with_field("vendor_name", json!("Acme"));
    let saved = database.create_record("change", draft, T0).unwrap();
    drop(database);

    let reopened = open(&folder);

    let library = reopened.trait_library().unwrap();
    assert_eq!(library.get("vendor").unwrap().fields, vendor_trait().fields);
    let catalog = reopened.type_catalog().unwrap();
    assert_eq!(catalog.get("change"), Some(&change_type()));
    assert_eq!(reopened.record("CHG-1").unwrap(), saved);
}

#[test]
fn a_record_key_is_the_types_prefix_and_its_own_number() {
    let folder = TempDir::new().unwrap();
    let mut database = database_with_change_type(&folder);

    let keys: Vec<String> = (0..3)
        .map(|_| create_change(&mut database, "Another").key)
        .collect();

    assert_eq!(keys, ["CHG-1", "CHG-2", "CHG-3"]);
}

#[test]
fn a_stored_definition_with_an_unknown_key_is_refused_when_read() {
    let folder = TempDir::new().unwrap();
    drop(database_with_change_type(&folder));
    let connection = rusqlite::Connection::open(folder.path().join("itil.db")).unwrap();
    let add_unknown_key = "UPDATE types SET definition = json_set(definition, '$.surprise', 1)";
    connection.execute(add_unknown_key, []).unwrap();

    let reopened = open(&folder);

    assert!(reopened.type_catalog().is_err());
}
