mod support;

use kernel::{RecordEvent, RequiredOnRule};
use serde_json::json;
use storage::{Database, RecordsHolding};
use support::*;
use tempfile::TempDir;

/// Three changes, two of which hold a vendor name.
fn database_with_three_changes(folder: &TempDir) -> Database {
    let mut database = database_with_change_type(folder);
    create_change_with_vendor(&mut database, "First");
    create_change_with_vendor(&mut database, "Second");
    create_change(&mut database, "Third");
    database
}

#[test]
fn planning_a_removal_counts_the_records_holding_values() {
    let folder = TempDir::new().unwrap();
    let database = database_with_three_changes(&folder);

    let impact = database.plan_trait_removal("vendor").unwrap();

    assert_eq!(impact.plan.types, ["change"]);
    assert_eq!(impact.plan.cleared_fields, ["vendor_name"]);
    let holding = RecordsHolding {
        type_key: "change".into(),
        records: 2,
    };
    assert_eq!(impact.records_holding_values, [holding]);
}

#[test]
fn the_plan_names_the_workflow_rules_that_name_the_fields() {
    let folder = TempDir::new().unwrap();
    let database = database_with_three_changes(&folder);

    let impact = database.plan_trait_removal("vendor").unwrap();

    let rule = RequiredOnRule {
        type_key: "change".into(),
        state: "assess".into(),
        fields: vec!["vendor_name".into()],
    };
    assert_eq!(impact.plan.rules, [rule]);
}

#[test]
fn planning_changes_nothing() {
    let folder = TempDir::new().unwrap();
    let database = database_with_three_changes(&folder);

    database.plan_trait_removal("vendor").unwrap();

    assert!(database.trait_library().unwrap().get("vendor").is_some());
    assert!(
        database
            .record("CHG-1")
            .unwrap()
            .fields
            .contains_key("vendor_name")
    );
}

#[test]
fn removing_a_trait_clears_its_fields_and_its_use_by_the_type() {
    let folder = TempDir::new().unwrap();
    let mut database = database_with_three_changes(&folder);

    database.remove_trait("vendor", T2).unwrap();

    for key in ["CHG-1", "CHG-2", "CHG-3"] {
        assert!(
            !database
                .record(key)
                .unwrap()
                .fields
                .contains_key("vendor_name")
        );
    }
    assert!(database.trait_library().unwrap().get("vendor").is_none());
    let catalog = database.type_catalog().unwrap();
    assert!(!catalog.get("change").unwrap().uses_trait("vendor"));
}

#[test]
fn removing_a_trait_keeps_each_cleared_value_in_the_log_with_its_record() {
    let folder = TempDir::new().unwrap();
    let mut database = database_with_three_changes(&folder);

    database.remove_trait("vendor", T2).unwrap();

    let events = database.events_of("CHG-2").unwrap();
    let RecordEvent::FieldCleared {
        id,
        field,
        from,
        trait_key,
        at,
    } = events.last().unwrap()
    else {
        panic!("expected a cleared field, got {events:?}");
    };
    let record = database.record("CHG-2").unwrap();
    assert_eq!((id, field.as_str()), (&record.id, "vendor_name"));
    assert_eq!(
        (from, trait_key.as_str(), at.as_str()),
        (&json!("Acme"), "vendor", T2)
    );
    assert_eq!(database.events_of("CHG-3").unwrap().len(), 1);
}

/// The kind of every logged event, oldest first.
fn logged_kinds(folder: &TempDir) -> Vec<String> {
    let connection = rusqlite::Connection::open(folder.path().join("itil.db")).unwrap();
    let mut statement = connection
        .prepare("SELECT kind FROM events ORDER BY id")
        .unwrap();
    let kinds = statement.query_map([], |row| row.get(0)).unwrap();
    kinds.collect::<Result<_, _>>().unwrap()
}

/// A restore takes the run of `field_cleared` events right before the removal entry as the removal's own.
#[test]
fn nothing_is_logged_between_the_cleared_values_and_the_removal_entry() {
    let folder = TempDir::new().unwrap();
    let mut database = database_with_three_changes(&folder);
    let logged_before = logged_kinds(&folder).len();

    database.remove_trait("vendor", T2).unwrap();

    let kinds = logged_kinds(&folder);
    let logged_by_removal = &kinds[logged_before..];
    assert_eq!(
        logged_by_removal,
        ["field_cleared", "field_cleared", "trait_removed"]
    );
}

#[test]
fn after_a_removal_a_record_can_move_to_the_state_whose_rule_named_the_fields() {
    let folder = TempDir::new().unwrap();
    let mut database = database_with_three_changes(&folder);

    database.remove_trait("vendor", T2).unwrap();

    assert!(database.move_record("CHG-3", "assess", T2).is_ok());
    let catalog = database.type_catalog().unwrap();
    assert!(catalog.get("change").unwrap().required_on.is_empty());
}

#[test]
fn a_base_trait_cannot_be_removed_and_nothing_changes() {
    let folder = TempDir::new().unwrap();
    let mut database = database_with_three_changes(&folder);
    let mut base = kernel::Trait::new("assignable", "Assignable");
    base.origin = kernel::TraitOrigin::Base;
    database.add_trait(base, T0).unwrap();

    let refusal = database.remove_trait("assignable", T2);

    assert!(refusal.is_err());
    assert!(
        database
            .trait_library()
            .unwrap()
            .get("assignable")
            .is_some()
    );
}
