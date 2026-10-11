mod support;

use kernel::{RecordType, Trait, TraitEdit, Workflow};
use storage::{Database, Pack, PackError, StorageError};
use support::*;
use tempfile::TempDir;

/// The trait "vendor" and the type "change" that uses it.
fn vendor_pack() -> Pack {
    Pack {
        traits: vec![vendor_trait()],
        types: vec![change_type()],
    }
}

fn database_with_vendor_pack(folder: &TempDir) -> Database {
    let mut database = open(folder);
    database.load_pack(&vendor_pack(), T0).unwrap();
    database
}

fn schema_events(folder: &TempDir) -> Vec<(String, String)> {
    let connection = rusqlite::Connection::open(folder.path().join("itil.db")).unwrap();
    let mut statement = connection
        .prepare("SELECT kind, happened_at FROM events WHERE record_id IS NULL ORDER BY id")
        .unwrap();
    let rows = statement
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
        .unwrap();
    rows.collect::<Result<_, _>>().unwrap()
}

fn type_without_states() -> RecordType {
    RecordType::new("broken", "Broken", "BRK", Workflow::chain(&[]))
}

fn assert_nothing_of_the_pack_was_kept(database: &Database) {
    assert!(database.trait_library().unwrap().get("vendor").is_none());
    assert!(database.type_catalog().unwrap().get("change").is_none());
}

#[test]
fn a_loaded_pack_lists_its_traits_as_base_and_its_types_after_reopening() {
    let folder = TempDir::new().unwrap();
    drop(database_with_vendor_pack(&folder));

    let reopened = open(&folder);

    let library = reopened.trait_library().unwrap();
    let vendor = library.get("vendor").unwrap();
    assert!(vendor.is_base());
    assert_eq!(vendor.fields, vendor_trait().fields);
    let catalog = reopened.type_catalog().unwrap();
    assert_eq!(catalog.get("change"), Some(&change_type()));
}

#[test]
fn each_trait_and_type_of_a_pack_has_its_event() {
    let folder = TempDir::new().unwrap();
    drop(database_with_vendor_pack(&folder));

    let events = schema_events(&folder);

    let expected = [("trait_added", T0), ("type_added", T0)];
    let expected: Vec<(String, String)> = expected
        .iter()
        .map(|(kind, at)| (kind.to_string(), at.to_string()))
        .collect();
    assert_eq!(events, expected);
}

#[test]
fn a_pack_with_an_invalid_type_is_refused_naming_it_and_keeps_nothing() {
    let folder = TempDir::new().unwrap();
    let mut database = open(&folder);
    let mut pack = vendor_pack();
    pack.types.push(type_without_states());

    let refusal = database.load_pack(&pack, T0).unwrap_err();

    assert!(matches!(&refusal, PackError::Type { key, .. } if key == "broken"));
    assert!(refusal.to_string().contains("\"broken\""));
    assert_nothing_of_the_pack_was_kept(&database);
    assert!(schema_events(&folder).is_empty());
}

#[test]
fn a_pack_with_a_trait_key_already_present_is_refused_naming_it_and_keeps_nothing() {
    let folder = TempDir::new().unwrap();
    let mut database = open(&folder);
    database
        .add_trait(Trait::new("vendor", "Vendor"), T0)
        .unwrap();

    let refusal = database.load_pack(&vendor_pack(), T1).unwrap_err();

    assert!(matches!(&refusal, PackError::Trait { key, .. } if key == "vendor"));
    assert!(database.type_catalog().unwrap().get("change").is_none());
    assert_eq!(schema_events(&folder).len(), 1);
}

#[test]
fn a_pack_with_a_type_key_already_present_is_refused_naming_it_and_keeps_nothing() {
    let folder = TempDir::new().unwrap();
    let mut database = open(&folder);
    let present = RecordType::new("change", "Change", "CHN", Workflow::chain(&["new"]));
    database.add_type(present, T0).unwrap();

    let refusal = database.load_pack(&vendor_pack(), T1).unwrap_err();

    assert!(matches!(&refusal, PackError::Type { key, .. } if key == "change"));
    assert!(database.trait_library().unwrap().get("vendor").is_none());
    assert_eq!(schema_events(&folder).len(), 1);
}

#[test]
fn a_base_trait_from_a_pack_cannot_be_edited() {
    let folder = TempDir::new().unwrap();
    let mut database = database_with_vendor_pack(&folder);

    let refusal = database
        .edit_trait("vendor", TraitEdit::new().with_name("Supplier"), T1)
        .unwrap_err();

    assert!(refusal.to_string().contains("\"vendor\" is a base trait"));
}

#[test]
fn a_base_trait_from_a_pack_cannot_be_removed() {
    let folder = TempDir::new().unwrap();
    let mut database = database_with_vendor_pack(&folder);

    let refusal = database.remove_trait("vendor", T1).unwrap_err();

    assert!(matches!(refusal, StorageError::Trait(_)));
    assert!(refusal.to_string().contains("\"vendor\" is a base trait"));
    assert!(database.trait_library().unwrap().get("vendor").is_some());
}

#[test]
fn opening_a_missing_file_says_it_created_it_and_reopening_says_not() {
    let folder = TempDir::new().unwrap();

    let created = open(&folder).created_file();
    let created_again = open(&folder).created_file();

    assert!(created);
    assert!(!created_again);
}
