//! TSK-053: a conflict names who holds each window: the trait's user field, else the assignee, else nobody.

#[path = "exclusive_support.rs"]
mod exclusive_support;

use exclusive_support::*;
use kernel::{
    BuiltinMode, BuiltinTrait, BuiltinValue, FieldDefinition, FieldKind, NewRecord, Trait,
};
use serde_json::json;
use storage::{Database, StorageError};
use tempfile::TempDir;

/// The booking trait with a user field "holder" ahead of the rule.
fn held_booking_trait() -> Trait {
    let mut booking = exclusive_booking_trait();
    let holder = FieldDefinition::new("holder", FieldKind::UserReference);
    booking.fields.insert(0, holder);
    booking
}

/// A 10:00–12:00 reservation of DB-3 built by `fill`, with assignees allowed.
fn reserve_with(database: &mut Database, fill: impl FnOnce(NewRecord) -> NewRecord) {
    let assignment = BuiltinTrait::Assignment;
    database
        .set_builtin_mode(assignment, BuiltinMode::On, AT)
        .unwrap();
    let draft = NewRecord::new("", 0, "Reserve")
        .with_field("resource", json!("DB-3"))
        .with_field("start", json!(time("10:00")))
        .with_field("end", json!(time("12:00")));
    database
        .create_record("reservation", fill(draft), AT)
        .unwrap();
}

/// The holders a refusal of an overlapping DB-3 reservation names.
fn holders_named(database: &mut Database) -> Vec<Option<String>> {
    match reserve(database, "DB-3", ("11:00", "13:00")) {
        Err(StorageError::WindowConflict { held }) => {
            held.into_iter().map(|window| window.holder).collect()
        }
        other => panic!("expected a window conflict, got {other:?}"),
    }
}

#[test]
fn the_holder_is_the_user_field_of_the_trait_before_the_assignee() {
    let folder = TempDir::new().unwrap();
    let mut database = database_with(&folder, held_booking_trait());
    reserve_with(&mut database, |draft| {
        let draft = draft.with_field("holder", json!("alice"));
        draft.with_builtin(BuiltinValue::Assignee, "bob")
    });

    assert_eq!(holders_named(&mut database), [Some("alice".to_owned())]);
}

#[test]
fn without_a_user_field_the_holder_is_the_assignee() {
    let folder = TempDir::new().unwrap();
    let mut database = database_with_exclusive_rule(&folder);
    reserve_with(&mut database, |draft| {
        draft.with_builtin(BuiltinValue::Assignee, "bob")
    });

    assert_eq!(holders_named(&mut database), [Some("bob".to_owned())]);
}

#[test]
fn a_conflict_names_the_key_values_the_windows_share() {
    let folder = TempDir::new().unwrap();
    let mut database = database_with_exclusive_rule(&folder);
    reserve_with(&mut database, |draft| draft);

    let refused = reserve(&mut database, "DB-3", ("11:00", "13:00"));

    let Err(StorageError::WindowConflict { held }) = refused else {
        panic!("expected a window conflict, got {refused:?}");
    };
    assert_eq!(json!(held[0].on), json!({ "resource": "DB-3" }));
}

#[test]
fn a_window_with_neither_names_no_holder() {
    let folder = TempDir::new().unwrap();
    let mut database = database_with_exclusive_rule(&folder);
    reserve_with(&mut database, |draft| draft);

    assert_eq!(holders_named(&mut database), [None]);
}
