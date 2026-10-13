//! TSK-041: a trait is added to a type that already has records (REQ-002 §2.8).

mod support;

use kernel::{FieldDefinition, FieldEdit, FieldKind, NewRecord, RecordType, Trait};
use serde_json::json;
use storage::Database;
use support::*;
use tempfile::TempDir;

fn cab_approval() -> Trait {
    Trait::new("cab_approval", "CAB approval")
        .with_field(FieldDefinition::new("cab_decision", FieldKind::Text).required())
}

/// The change type with the record CHG-1, and the custom trait "cab_approval" in the library.
fn database_with_a_change_and_cab(folder: &TempDir) -> Database {
    let mut database = database_with_change_type(folder);
    create_change(&mut database, "Upgrade");
    database.add_trait(cab_approval(), T0).unwrap();
    database
}

fn schema_events(folder: &TempDir) -> Vec<(String, String)> {
    let connection = rusqlite::Connection::open(folder.path().join("itil.db")).unwrap();
    let sql = "SELECT kind, payload FROM events WHERE record_id IS NULL ORDER BY id";
    let mut statement = connection.prepare(sql).unwrap();
    let rows = statement.query_map([], |row| Ok((row.get(0)?, row.get(1)?)));
    rows.unwrap().collect::<Result<_, _>>().unwrap()
}

#[test]
fn an_added_trait_is_kept_and_existing_records_stay_as_they_were() {
    let folder = TempDir::new().unwrap();
    let mut database = database_with_a_change_and_cab(&folder);
    let before = database.record("CHG-1").unwrap();

    let edited = database
        .add_trait_to_type("change", "cab_approval", T1)
        .unwrap();

    let reopened = open(&folder);
    assert_eq!(edited, change_type().with_trait("cab_approval"));
    assert_eq!(
        reopened.type_catalog().unwrap().get("change"),
        Some(&edited)
    );
    assert_eq!(reopened.record("CHG-1").unwrap(), before);
}

#[test]
fn new_records_set_the_added_fields_and_old_ones_fill_them_on_their_next_change() {
    let folder = TempDir::new().unwrap();
    let mut database = database_with_a_change_and_cab(&folder);
    database
        .add_trait_to_type("change", "cab_approval", T1)
        .unwrap();
    let draft = NewRecord::new("", 0, "New").with_field("cab_decision", json!("approved"));

    let created = database.create_record("change", draft, T2).unwrap();
    let summary_only = database.change_field("CHG-1", FieldEdit::set("summary", json!("x")), T2);
    let filled = database.change_field("CHG-1", FieldEdit::set("cab_decision", json!("ok")), T2);

    assert_eq!(created.fields["cab_decision"], json!("approved"));
    assert!(summary_only.is_err(), "the required field is checked");
    assert!(filled.is_ok(), "{filled:?}");
}

#[test]
fn the_edit_is_logged_as_the_edited_type_which_reads_back() {
    let folder = TempDir::new().unwrap();
    let mut database = database_with_a_change_and_cab(&folder);

    let edited = database
        .add_trait_to_type("change", "cab_approval", T1)
        .unwrap();

    let (kind, payload) = schema_events(&folder).pop().unwrap();
    assert_eq!(kind, "type_edited");
    assert_eq!(
        serde_json::from_str::<RecordType>(&payload).unwrap(),
        edited
    );
}

#[test]
fn a_refused_edit_changes_nothing_and_logs_nothing() {
    let folder = TempDir::new().unwrap();
    let mut database = database_with_a_change_and_cab(&folder);
    let catalog = database.type_catalog().unwrap();
    let logged = schema_events(&folder);

    let unknown_trait = database.add_trait_to_type("change", "ghost", T1);
    let used_already = database.add_trait_to_type("change", "vendor", T1);
    let unknown_type = database.add_trait_to_type("ghost", "cab_approval", T1);

    assert!(unknown_trait.unwrap_err().to_string().contains("\"ghost\""));
    assert!(used_already.unwrap_err().to_string().contains("\"vendor\""));
    assert!(unknown_type.unwrap_err().to_string().contains("\"ghost\""));
    assert_eq!(database.type_catalog().unwrap(), catalog);
    assert_eq!(schema_events(&folder), logged);
}
