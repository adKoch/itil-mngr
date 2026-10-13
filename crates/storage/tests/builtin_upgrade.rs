//! Turning the built-in assignment on in a database made by 0.1, whose pack gave every type the base trait
//! `assignment`: the values move to the built-in values, the trait goes, and the log keeps what it held.

mod builtin_upgrade_support;

use builtin_upgrade_support::support::T0;
use builtin_upgrade_support::{turn_assignment, zero_one_database};
use kernel::{BuiltinMode, BuiltinModes, Record, RecordEvent, User};
use serde_json::json;
use tempfile::TempDir;

fn kinds(events: &[RecordEvent]) -> Vec<&str> {
    events.iter().map(RecordEvent::kind).collect()
}

#[test]
fn turning_assignment_on_moves_the_values_to_the_builtin_ones() {
    let folder = TempDir::new().unwrap();
    let mut database = zero_one_database(&folder);

    turn_assignment(&mut database, BuiltinMode::On).unwrap();

    let incident = database.record("INC-1").unwrap();
    assert_eq!(incident.builtin.assignee.as_deref(), Some("adam"));
    assert_eq!(incident.builtin.assignment_group.as_deref(), Some("dba"));
    assert!(incident.fields.is_empty());
    assert_eq!(database.record("TSK-1").unwrap().builtin.assignee, None);
}

#[test]
fn the_old_trait_is_gone_and_detached_from_every_type() {
    let folder = TempDir::new().unwrap();
    let mut database = zero_one_database(&folder);

    turn_assignment(&mut database, BuiltinMode::On).unwrap();

    assert!(
        database
            .trait_library()
            .unwrap()
            .get("assignment")
            .is_none()
    );
    let catalog = database.type_catalog().unwrap();
    assert!(
        catalog
            .types()
            .iter()
            .all(|record_type| record_type.trait_keys.is_empty())
    );
}

#[test]
fn the_history_shows_the_move_and_keeps_the_old_values() {
    let folder = TempDir::new().unwrap();
    let mut database = zero_one_database(&folder);

    turn_assignment(&mut database, BuiltinMode::On).unwrap();

    let events = database.events_of("INC-1").unwrap();
    let expected = [
        "created",
        "builtin_changed",
        "builtin_changed",
        "field_cleared",
        "field_cleared",
    ];
    assert_eq!(kinds(&events), expected);
    let RecordEvent::FieldCleared {
        field,
        from,
        trait_key,
        ..
    } = &events[3]
    else {
        panic!("not a cleared field: {:?}", events[3]);
    };
    assert_eq!(
        (field.as_str(), from, trait_key.as_str()),
        ("assignee", &json!("adam"), "assignment")
    );
}

#[test]
fn a_refused_move_names_the_records_and_values_and_changes_nothing() {
    let folder = TempDir::new().unwrap();
    let mut database = zero_one_database(&folder);
    database.add_user(User::new("eve", None), T0).unwrap();
    let before: Vec<Record> = database.all_records().unwrap();

    let refusal = turn_assignment(&mut database, BuiltinMode::Enforced).unwrap_err();

    assert_eq!(
        refusal.to_string(),
        "the values of the old assignment trait cannot move to the built-in values: \
         INC-1 assignee: \"adam\" is not a known user; INC-1 assignment_group: \"dba\" is not a known group"
    );
    assert_eq!(database.all_records().unwrap(), before);
    assert_eq!(database.builtin_modes().unwrap(), BuiltinModes::default());
    assert!(
        database
            .trait_library()
            .unwrap()
            .get("assignment")
            .is_some()
    );
    assert_eq!(kinds(&database.events_of("INC-1").unwrap()), ["created"]);
}
