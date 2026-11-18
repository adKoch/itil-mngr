//! TSK-050: a write whose exclusive window overlaps an open record with the same key is refused (REQ-003 §2.1).

#[path = "exclusive_support.rs"]
mod exclusive_support;

use exclusive_support::*;
use kernel::{FieldEdit, RecordEdit};
use serde_json::json;
use tempfile::TempDir;

#[test]
fn an_overlapping_record_is_refused_naming_the_open_one_and_nothing_is_written() {
    let folder = TempDir::new().unwrap();
    let mut database = database_with_exclusive_rule(&folder);
    reserve(&mut database, "DB-3", ("10:00", "12:00")).unwrap();
    let events_before = count_rows(&database_path(&folder), "events");

    let refused = reserve(&mut database, "DB-3", ("11:00", "13:00"));

    assert_eq!(held_windows(refused), [window("RSV-1", ("10:00", "12:00"))]);
    assert_eq!(database.records_of_type("reservation").unwrap().len(), 1);
    assert_eq!(count_rows(&database_path(&folder), "events"), events_before);
}

#[test]
fn every_conflicting_record_is_named() {
    let folder = TempDir::new().unwrap();
    let mut database = database_with_exclusive_rule(&folder);
    reserve(&mut database, "DB-3", ("09:00", "11:00")).unwrap();
    reserve(&mut database, "DB-3", ("11:00", "13:00")).unwrap();

    let refused = reserve(&mut database, "DB-3", ("10:00", "12:00"));

    let expected = [
        window("RSV-1", ("09:00", "11:00")),
        window("RSV-2", ("11:00", "13:00")),
    ];
    assert_eq!(held_windows(refused), expected);
}

#[test]
fn windows_of_other_keys_or_that_only_touch_are_written() {
    let folder = TempDir::new().unwrap();
    let mut database = database_with_exclusive_rule(&folder);
    reserve(&mut database, "DB-3", ("10:00", "12:00")).unwrap();

    reserve(&mut database, "DB-4", ("10:00", "12:00")).unwrap();
    reserve(&mut database, "DB-3", ("12:00", "13:00")).unwrap();

    assert_eq!(database.records_of_type("reservation").unwrap().len(), 3);
}

#[test]
fn moving_an_end_into_another_window_is_refused_and_the_record_kept() {
    let folder = TempDir::new().unwrap();
    let mut database = database_with_exclusive_rule(&folder);
    reserve(&mut database, "DB-3", ("12:00", "14:00")).unwrap();
    reserve(&mut database, "DB-3", ("10:00", "12:00")).unwrap();

    let moved_end = FieldEdit::set("end", json!(time("13:00")));
    let refused = database.change_field("RSV-2", moved_end, AT);

    assert_eq!(held_windows(refused), [window("RSV-1", ("12:00", "14:00"))]);
    let kept = database.record("RSV-2").unwrap();
    assert_eq!(field(&kept, "end"), json!(time("12:00")));
    assert_eq!(database.events_of("RSV-2").unwrap().len(), 1);
}

#[test]
fn changing_the_key_onto_a_held_window_is_refused() {
    let folder = TempDir::new().unwrap();
    let mut database = database_with_exclusive_rule(&folder);
    reserve(&mut database, "DB-3", ("10:00", "12:00")).unwrap();
    reserve(&mut database, "DB-4", ("10:00", "12:00")).unwrap();

    let refused = database.change_field("RSV-2", FieldEdit::set("resource", json!("DB-3")), AT);

    assert_eq!(held_windows(refused), [window("RSV-1", ("10:00", "12:00"))]);
}

#[test]
fn reopening_a_cancelled_record_whose_window_is_taken_is_refused() {
    let folder = TempDir::new().unwrap();
    let mut database = database_with_exclusive_rule(&folder);
    reserve(&mut database, "DB-3", ("10:00", "12:00")).unwrap();
    database.move_record("RSV-1", "cancelled", AT).unwrap();
    reserve(&mut database, "DB-3", ("11:00", "13:00")).unwrap();

    let refused = database.move_record("RSV-1", "active", AT);

    assert_eq!(held_windows(refused), [window("RSV-2", ("11:00", "13:00"))]);
    assert_eq!(database.record("RSV-1").unwrap().state, "cancelled");
}

#[test]
fn a_record_that_is_not_open_neither_holds_nor_asks_for_a_window() {
    let folder = TempDir::new().unwrap();
    let mut database = database_with_exclusive_rule(&folder);
    reserve(&mut database, "DB-3", ("10:00", "12:00")).unwrap();
    database.move_record("RSV-1", "cancelled", AT).unwrap();
    reserve(&mut database, "DB-3", ("11:00", "13:00")).unwrap();

    let moved_start = FieldEdit::set("start", json!(time("11:30")));
    database.change_field("RSV-1", moved_start, AT).unwrap();
}

#[test]
fn records_overlapping_before_the_rule_stay_and_only_their_window_changes_are_checked() {
    let folder = TempDir::new().unwrap();
    let mut database = database_with(&folder, booking_trait());
    reserve(&mut database, "DB-3", ("10:00", "12:00")).unwrap();
    reserve(&mut database, "DB-3", ("11:00", "13:00")).unwrap();
    drop(database);
    let mut database = reopened_with_rule(&folder);

    let retitled = vec![RecordEdit::Title("Reserve DB-3".to_owned())];
    database.change_record("RSV-2", retitled, AT).unwrap();
    database.move_record("RSV-2", "active", AT).unwrap();
    let later_end = FieldEdit::set("end", json!(time("14:00")));
    let refused = database.change_field("RSV-2", later_end, AT);

    assert_eq!(held_windows(refused), [window("RSV-1", ("10:00", "12:00"))]);
}

/// The stored trait gains the rule, as if a later version of its pack declared it.
fn reopened_with_rule(folder: &TempDir) -> storage::Database {
    let connection = rusqlite::Connection::open(database_path(folder)).unwrap();
    let rule = r#"{"on":["resource"],"start":"start","end":"end"}"#;
    let sql = "UPDATE traits SET definition = json_set(definition, '$.exclusive', json(?1)) \
               WHERE name = 'booking'";
    assert_eq!(connection.execute(sql, [rule]).unwrap(), 1);
    drop(connection);
    storage::Database::open(&database_path(folder)).unwrap()
}
