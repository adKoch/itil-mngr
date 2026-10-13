//! Turning the built-in assignment on in a database made by 0.1, whose pack gave every type the base trait
//! `assignment`: the values move to the built-in values, the trait goes, and the log keeps what it held.

mod support;

use kernel::{
    BuiltinMode, BuiltinModes, BuiltinTrait, FieldDefinition, FieldKind, NewRecord, Record,
    RecordEvent, RecordType, Trait, User, Workflow,
};
use serde_json::json;
use storage::{BuiltinModeError, Database, Pack};
use support::*;
use tempfile::TempDir;

/// The trait as 0.1's pack shipped it, on an incident and a task type.
fn zero_one_pack() -> Pack {
    let old = Trait::new("assignment", "Assignment")
        .with_field(FieldDefinition::new("assignee", FieldKind::UserReference))
        .with_field(FieldDefinition::new("assignment_group", FieldKind::Text));
    let typed = |key: &str, prefix: &str| {
        RecordType::new(key, key, prefix, Workflow::chain(&["new", "closed"]))
            .with_trait("assignment")
    };
    Pack {
        traits: vec![old],
        types: vec![typed("incident", "INC"), typed("task", "TSK")],
    }
}

/// INC-1 assigned to adam in dba, TSK-1 assigned to no one; every built-in off, as in 0.1.
fn zero_one_database(folder: &TempDir) -> Database {
    let mut database = open(folder);
    database.load_pack(&zero_one_pack(), T0).unwrap();
    let assigned = NewRecord::new("", 0, "Database down")
        .with_field("assignee", json!("adam"))
        .with_field("assignment_group", json!("dba"));
    database.create_record("incident", assigned, T0).unwrap();
    database
        .create_record("task", NewRecord::new("", 0, "Patch"), T0)
        .unwrap();
    database
}

fn turn_assignment(database: &mut Database, mode: BuiltinMode) -> Result<(), BuiltinModeError> {
    database
        .set_builtin_mode(BuiltinTrait::Assignment, mode, T1)
        .map(|_| ())
}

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

#[test]
fn without_the_old_trait_only_the_mode_changes() {
    let folder = TempDir::new().unwrap();
    let mut database = database_with_change_type(&folder);
    let change = create_change_with_vendor(&mut database, "Upgrade");
    let (library, catalog) = (
        database.trait_library().unwrap(),
        database.type_catalog().unwrap(),
    );

    turn_assignment(&mut database, BuiltinMode::On).unwrap();

    assert_eq!(
        database.builtin_modes().unwrap().assignment,
        BuiltinMode::On
    );
    assert_eq!(database.record("CHG-1").unwrap(), change);
    assert_eq!(
        database.events_of("CHG-1").unwrap(),
        vec![change.creation_event()]
    );
    assert_eq!(database.trait_library().unwrap(), library);
    assert_eq!(database.type_catalog().unwrap(), catalog);
}

#[test]
fn restoring_the_moved_trait_gives_its_values_back() {
    let folder = TempDir::new().unwrap();
    let mut database = zero_one_database(&folder);
    turn_assignment(&mut database, BuiltinMode::On).unwrap();

    let restored = database.restore_trait("assignment", T2).unwrap();

    assert_eq!(restored.records_getting_values, ["INC-1"]);
    let incident = database.record("INC-1").unwrap();
    assert_eq!(incident.fields.get("assignment_group"), Some(&json!("dba")));
}
