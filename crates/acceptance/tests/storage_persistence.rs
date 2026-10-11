//! TSK-006: traits, types and records persisted with the event log.

mod support;

use kernel::{FieldEdit, NewRecord, Record, RecordEvent, TraitOrigin};
use serde_json::json;
use storage::{Database, RecordsHolding, StorageError};
use support::{NOW, change_type, vendor, workspace_with_types};

fn draft(title: &str) -> NewRecord {
    NewRecord::new("ignored", 0, title)
}

fn change_with_vendor(database: &mut Database, title: &str, vendor_name: &str) -> Record {
    let held = draft(title).with_field("vendor_name", json!(vendor_name));
    database.create_record("change", held, NOW).unwrap()
}

fn event_kinds(database: &Database, id: &str) -> Vec<&'static str> {
    let events = database.events_of(id).unwrap();
    events.iter().map(RecordEvent::kind).collect()
}

#[test]
fn test_traits_types_and_records_read_back_equal_after_reopening() {
    let mut workspace = workspace_with_types();
    let saved = change_with_vendor(&mut workspace.database, "Patch", "Acme");
    drop(workspace.database);
    let reopened = Database::open(&workspace.path).unwrap();
    let stored_trait = reopened
        .trait_library()
        .unwrap()
        .get("vendor")
        .cloned()
        .unwrap();
    assert_eq!(stored_trait, vendor());
    assert_eq!(stored_trait.origin, TraitOrigin::Custom);
    let stored_type = reopened
        .type_catalog()
        .unwrap()
        .get("change")
        .cloned()
        .unwrap();
    assert_eq!(stored_type, change_type().with_trait("vendor"));
    assert_eq!(reopened.record("CHG-1").unwrap(), saved);
    assert_eq!(saved.key, "CHG-1");
}

#[test]
fn test_base_traits_stay_base_after_reopening() {
    let workspace = workspace_with_types();
    drop(workspace.database);
    let library = Database::open(&workspace.path)
        .unwrap()
        .trait_library()
        .unwrap();
    assert!(library.get("planned_window").unwrap().is_base());
}

#[test]
fn test_a_created_changed_and_moved_record_has_three_events_in_order() {
    let mut workspace = workspace_with_types();
    let database = &mut workspace.database;
    database
        .create_record("change", draft("Patch"), "2026-11-01T08:00:00Z")
        .unwrap();
    let edit = FieldEdit::set("change_type", json!("normal"));
    database
        .change_field("CHG-1", edit, "2026-11-01T09:00:00Z")
        .unwrap();
    database
        .move_record("CHG-1", "assess", "2026-11-01T10:00:00Z")
        .unwrap();
    let events = database.events_of("CHG-1").unwrap();
    assert_eq!(
        event_kinds(database, "CHG-1"),
        ["created", "field_changed", "moved"]
    );
    let times: Vec<&str> = events.iter().map(RecordEvent::at).collect();
    assert_eq!(
        times,
        [
            "2026-11-01T08:00:00Z",
            "2026-11-01T09:00:00Z",
            "2026-11-01T10:00:00Z"
        ]
    );
    assert!(matches!(
        &events[1],
        RecordEvent::FieldChanged { field, from: None, to: Some(to), .. }
            if field == "change_type" && to == "normal"
    ));
    assert!(
        matches!(&events[2], RecordEvent::Moved { from, to, .. } if from == "new" && to == "assess")
    );
}

#[test]
fn test_a_field_change_logs_the_old_value_as_well_as_the_new_one() {
    let mut workspace = workspace_with_types();
    let database = &mut workspace.database;
    change_with_vendor(database, "Patch", "Acme");
    database
        .change_field("CHG-1", FieldEdit::set("vendor_name", json!("Globex")), NOW)
        .unwrap();
    let events = database.events_of("CHG-1").unwrap();
    assert!(matches!(
        &events[1],
        RecordEvent::FieldChanged { from: Some(from), to: Some(to), .. }
            if from == "Acme" && to == "Globex"
    ));
}

fn three_changes_two_with_vendor(database: &mut Database) {
    change_with_vendor(database, "One", "Acme");
    database.create_record("change", draft("Two"), NOW).unwrap();
    change_with_vendor(database, "Three", "Globex");
}

#[test]
fn test_a_removal_plan_counts_the_records_holding_values() {
    let mut workspace = workspace_with_types();
    three_changes_two_with_vendor(&mut workspace.database);
    let impact = workspace.database.plan_trait_removal("vendor").unwrap();
    assert_eq!(impact.plan.types, ["change"]);
    assert_eq!(impact.plan.cleared_fields, ["vendor_name"]);
    let expected = RecordsHolding {
        type_key: "change".to_owned(),
        records: 2,
    };
    assert_eq!(impact.records_holding_values, [expected]);
    assert!(
        workspace
            .database
            .trait_library()
            .unwrap()
            .get("vendor")
            .is_some()
    );
}

#[test]
fn test_planning_a_removal_changes_no_record() {
    let mut workspace = workspace_with_types();
    three_changes_two_with_vendor(&mut workspace.database);
    workspace.database.plan_trait_removal("vendor").unwrap();
    let record = workspace.database.record("CHG-1").unwrap();
    assert_eq!(record.fields.get("vendor_name"), Some(&json!("Acme")));
    assert_eq!(event_kinds(&workspace.database, "CHG-1"), ["created"]);
}

fn cleared_events(database: &Database, id: &str) -> Vec<RecordEvent> {
    let events = database.events_of(id).unwrap();
    events
        .into_iter()
        .filter(|event| event.kind() == "field_cleared")
        .collect()
}

#[test]
fn test_a_removal_clears_the_field_and_keeps_each_value_in_the_log() {
    let mut workspace = workspace_with_types();
    three_changes_two_with_vendor(&mut workspace.database);
    workspace
        .database
        .remove_trait("vendor", "2026-11-02T08:00:00Z")
        .unwrap();
    drop(workspace.database);
    let database = Database::open(&workspace.path).unwrap();
    for id in ["CHG-1", "CHG-2", "CHG-3"] {
        assert!(
            !database
                .record(id)
                .unwrap()
                .fields
                .contains_key("vendor_name"),
            "{id}"
        );
    }
    assert!(database.trait_library().unwrap().get("vendor").is_none());
    assert!(
        !database
            .type_catalog()
            .unwrap()
            .get("change")
            .unwrap()
            .uses_trait("vendor")
    );
    assert!(matches!(
        &cleared_events(&database, "CHG-1")[..],
        [RecordEvent::FieldCleared { field, from, .. }] if field == "vendor_name" && from == "Acme"
    ));
    assert!(matches!(
        &cleared_events(&database, "CHG-3")[..],
        [RecordEvent::FieldCleared { from, .. }] if from == "Globex"
    ));
    assert!(cleared_events(&database, "CHG-2").is_empty());
}

#[test]
fn test_a_base_trait_cannot_be_removed_from_storage() {
    let mut workspace = workspace_with_types();
    let error = workspace
        .database
        .remove_trait("planned_window", NOW)
        .unwrap_err();
    assert!(
        error.to_string().contains("base traits are fixed"),
        "{error}"
    );
}

fn refused_update_leaves_nothing(workspace: &mut support::Workspace) -> Result<(), StorageError> {
    let database = &mut workspace.database;
    let start = FieldEdit::set("planned_start", json!("2026-11-02T10:00:00Z"));
    database.change_field("CHG-1", start, NOW)?;
    let end = FieldEdit::set("planned_end", json!("2026-11-02T09:00:00Z"));
    database.change_field("CHG-1", end, NOW).map(|_| ())
}

#[test]
fn test_a_refused_field_change_leaves_record_and_log_unchanged() {
    let mut workspace = workspace_with_types();
    workspace
        .database
        .create_record("change", draft("Patch"), NOW)
        .unwrap();
    let result = refused_update_leaves_nothing(&mut workspace);
    assert!(result.is_err());
    let database = &workspace.database;
    let record = database.record("CHG-1").unwrap();
    assert!(!record.fields.contains_key("planned_end"));
    assert_eq!(event_kinds(database, "CHG-1"), ["created", "field_changed"]);
}

#[test]
fn test_a_refused_move_leaves_record_and_log_unchanged() {
    let mut workspace = workspace_with_types();
    let database = &mut workspace.database;
    database
        .create_record("change", draft("Patch"), NOW)
        .unwrap();
    assert!(database.move_record("CHG-1", "scheduled", NOW).is_err());
    assert!(database.move_record("CHG-1", "authorize", NOW).is_err());
    assert_eq!(database.record("CHG-1").unwrap().state, "new");
    assert_eq!(event_kinds(database, "CHG-1"), ["created"]);
}

#[test]
fn test_a_refused_creation_leaves_no_record_and_wastes_no_number() {
    let mut workspace = workspace_with_types();
    let database = &mut workspace.database;
    let invalid = draft("Bad").with_field("change_type", json!("weird"));
    assert!(database.create_record("change", invalid, NOW).is_err());
    assert!(database.record("CHG-1").is_err());
    let created = database
        .create_record("change", draft("Good"), NOW)
        .unwrap();
    assert_eq!(created.key, "CHG-1");
    assert_eq!(created.number, 1);
}

#[test]
fn test_a_refused_trait_is_not_saved() {
    let mut workspace = workspace_with_types();
    let clashing = kernel::Trait::new("again", "Again").with_field(kernel::FieldDefinition::new(
        "vendor_name",
        kernel::FieldKind::Text,
    ));
    assert!(workspace.database.add_trait(clashing, NOW).is_err());
    assert!(
        workspace
            .database
            .trait_library()
            .unwrap()
            .get("again")
            .is_none()
    );
}
