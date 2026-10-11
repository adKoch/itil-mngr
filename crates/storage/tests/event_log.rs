mod support;

use kernel::{FieldEdit, RecordEvent};
use serde_json::json;
use support::*;
use tempfile::TempDir;

#[test]
fn a_created_changed_and_moved_record_has_three_events_in_order() {
    let folder = TempDir::new().unwrap();
    let mut database = database_with_change_type(&folder);
    let record = create_change(&mut database, "Upgrade");
    let edit = FieldEdit::set("vendor_name", json!("Acme"));
    database.change_field(&record.id, edit, T1).unwrap();
    database.move_record(&record.id, "assess", T2).unwrap();

    let events = database.events_of(&record.id).unwrap();

    let kinds: Vec<&str> = events.iter().map(RecordEvent::kind).collect();
    assert_eq!(kinds, ["created", "field_changed", "moved"]);
    let times: Vec<&str> = events.iter().map(RecordEvent::at).collect();
    assert_eq!(times, [T0, T1, T2]);
}

#[test]
fn a_field_change_event_holds_the_old_and_the_new_value() {
    let folder = TempDir::new().unwrap();
    let mut database = database_with_change_type(&folder);
    let record = create_change(&mut database, "Upgrade");
    database
        .change_field(&record.id, FieldEdit::set("summary", json!("a")), T1)
        .unwrap();
    database
        .change_field(&record.id, FieldEdit::set("summary", json!("b")), T2)
        .unwrap();

    let events = database.events_of(&record.id).unwrap();

    let RecordEvent::FieldChanged { from, to, .. } = &events[2] else {
        panic!("expected a field change, got {:?}", events[2]);
    };
    assert_eq!((from, to), (&Some(json!("a")), &Some(json!("b"))));
}

#[test]
fn saving_a_trait_and_a_type_is_logged_without_a_record() {
    let folder = TempDir::new().unwrap();
    drop(database_with_change_type(&folder));
    let connection = rusqlite::Connection::open(folder.path().join("itil.db")).unwrap();

    let kinds: Vec<String> = connection
        .prepare("SELECT kind FROM events WHERE record_id IS NULL ORDER BY id")
        .unwrap()
        .query_map([], |row| row.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();

    assert_eq!(kinds, ["trait_added", "type_added"]);
}
