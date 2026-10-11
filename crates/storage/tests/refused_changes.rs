mod support;

use kernel::{FieldDefinition, FieldEdit, FieldKind, NewRecord, Trait, TraitEdit};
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
    assert_eq!(create_change(&mut database, "Next").key, "CHG-1");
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
fn a_trait_field_named_like_a_types_own_field_is_refused_and_the_database_stays_usable() {
    let folder = TempDir::new().unwrap();
    let mut database = database_with_change_type(&folder);
    let kept = create_change(&mut database, "Kept");
    let clashing =
        Trait::new("notes", "Notes").with_field(FieldDefinition::new("summary", FieldKind::Text));
    let widened = TraitEdit::new().with_fields(vec![
        FieldDefinition::new("vendor_name", FieldKind::Text),
        FieldDefinition::new("summary", FieldKind::Text),
    ]);

    let added = database.add_trait(clashing, T1);
    let edited = database.edit_trait("vendor", widened, T1);

    assert!(added.is_err() && edited.is_err());
    assert!(database.trait_library().unwrap().get("notes").is_none());
    assert_eq!(database.record(&kept.id).unwrap(), kept);
    assert!(database.type_catalog().is_ok());
}

#[test]
fn a_type_the_kernel_refuses_is_not_saved() {
    let folder = TempDir::new().unwrap();
    let mut database = database_with_change_type(&folder);

    let duplicate = database.add_type(change_type(), T1);

    assert!(duplicate.is_err());
    assert_eq!(database.type_catalog().unwrap().types().len(), 1);
}
