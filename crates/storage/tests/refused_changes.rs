mod support;

use kernel::{FieldEdit, NewRecord};
use serde_json::json;
use support::*;
use tempfile::TempDir;

#[test]
fn a_refused_field_change_leaves_the_record_and_the_log_unchanged() {
    let folder = TempDir::new().unwrap();
    let mut database = database_with_change_type(&folder);
    let kept = create_change(&mut database, "Kept");
    let events_before = database.events_of(&kept.id).unwrap();

    let refusal = database.change_field(&kept.id, FieldEdit::set("colour", json!("red")), T1);

    assert!(refusal.is_err());
    assert_eq!(database.record(&kept.id).unwrap(), kept);
    assert_eq!(database.events_of(&kept.id).unwrap(), events_before);
}

#[test]
fn a_refused_record_takes_no_number() {
    let folder = TempDir::new().unwrap();
    let mut database = database_with_change_type(&folder);
    let bad_draft = NewRecord::new("", 0, "Bad").with_field("colour", json!("red"));

    let refusal = database.create_record("change", bad_draft, T1);

    assert!(refusal.is_err());
    assert_eq!(create_change(&mut database, "Next").id, "CHG-1");
}

#[test]
fn a_move_the_workflow_does_not_allow_changes_nothing() {
    let folder = TempDir::new().unwrap();
    let mut database = database_with_change_type(&folder);
    let kept = create_change(&mut database, "Kept");

    let refusal = database.move_record(&kept.id, "closed", T1);

    assert!(refusal.is_err());
    assert_eq!(database.record(&kept.id).unwrap(), kept);
    assert_eq!(database.events_of(&kept.id).unwrap().len(), 1);
}

#[test]
fn a_type_the_kernel_refuses_is_not_saved() {
    let folder = TempDir::new().unwrap();
    let mut database = database_with_change_type(&folder);

    let duplicate = database.add_type(change_type(), T1);

    assert!(duplicate.is_err());
    assert_eq!(database.type_catalog().unwrap().types().len(), 1);
}
