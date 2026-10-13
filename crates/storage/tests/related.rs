//! TSK-040: the open records that share a record's service, configuration item or scope (REQ-002 §2.7).

mod support;

use kernel::{
    BuiltinMode, BuiltinTrait, BuiltinValue, FieldDefinition, FieldKind, NewRecord, RecordType,
    Scope, Trait, Workflow,
};
use serde_json::json;
use storage::{Database, SharedValue, SharingRecord, StorageError};
use support::{T0, open};
use tempfile::TempDir;

/// Incidents end done (`closed`), problems end cancelled; both hold a service and a configuration item. Scope is
/// on, with the scope `checkout`.
fn database(folder: &TempDir) -> Database {
    let mut database = open(folder);
    database.add_trait(service_context(), T0).unwrap();
    let incident_workflow = Workflow::chain(&["new", "closed"]);
    let incident = RecordType::new("incident", "Incident", "INC", incident_workflow);
    let problem_workflow = Workflow::chain(&["new", "cancelled"]);
    let problem = RecordType::new("problem", "Problem", "PRB", problem_workflow);
    database
        .add_type(incident.with_trait("service_context"), T0)
        .unwrap();
    let problem = problem.with_trait("service_context");
    database.add_type(problem, T0).unwrap();
    database
        .set_builtin_mode(BuiltinTrait::Scope, BuiltinMode::On, T0)
        .unwrap();
    database
        .add_scope(Scope::new("checkout", "Checkout"), T0)
        .unwrap();
    database
}

/// The pack's trait of the same name: a service and a configuration item, both text.
fn service_context() -> Trait {
    Trait::new("service_context", "Service context")
        .with_field(FieldDefinition::new("service", FieldKind::Text))
        .with_field(FieldDefinition::new("configuration_item", FieldKind::Text))
}

fn on_item(item: &str) -> NewRecord {
    NewRecord::new("", 0, "Record").with_field("configuration_item", json!(item))
}

fn create(database: &mut Database, type_key: &str, draft: NewRecord) -> String {
    database.create_record(type_key, draft, T0).unwrap().key
}

fn keys(related: &[SharingRecord]) -> Vec<&str> {
    related
        .iter()
        .map(|found| found.record.key.as_str())
        .collect()
}

fn shared(name: &str, value: &str) -> SharedValue {
    SharedValue {
        name: name.to_owned(),
        value: value.to_owned(),
    }
}

#[test]
fn records_on_the_same_item_are_related_and_others_are_not() {
    let folder = TempDir::new().unwrap();
    let mut database = database(&folder);
    let source = create(&mut database, "incident", on_item("pg-main-01"));
    create(&mut database, "incident", on_item("pg-main-01"));
    create(&mut database, "incident", on_item("auth-01"));
    create(&mut database, "problem", on_item("pg-main-01"));

    let related = database.related_records(&source).unwrap();

    assert_eq!(keys(&related), ["INC-2", "PRB-1"]);
    assert_eq!(
        related[0].shared,
        [shared("configuration_item", "pg-main-01")]
    );
    assert!(!related[0].linked);
}

#[test]
fn every_value_shared_is_named_service_item_then_scope() {
    let folder = TempDir::new().unwrap();
    let mut database = database(&folder);
    let draft = on_item("pg-main-01")
        .with_field("service", json!("payments"))
        .with_builtin(BuiltinValue::Scope, "checkout");
    let source = create(&mut database, "incident", draft.clone());
    create(&mut database, "incident", draft);
    let only_scope = NewRecord::new("", 0, "Record").with_builtin(BuiltinValue::Scope, "checkout");
    create(&mut database, "problem", only_scope);

    let related = database.related_records(&source).unwrap();

    let all_three = [
        shared("service", "payments"),
        shared("configuration_item", "pg-main-01"),
        shared("scope", "checkout"),
    ];
    assert_eq!(related[0].shared, all_three);
    assert_eq!(related[1].shared, [shared("scope", "checkout")]);
}

#[test]
fn done_and_cancelled_records_are_left_out() {
    let folder = TempDir::new().unwrap();
    let mut database = database(&folder);
    let source = create(&mut database, "incident", on_item("pg-main-01"));
    let closed = create(&mut database, "incident", on_item("pg-main-01"));
    let cancelled = create(&mut database, "problem", on_item("pg-main-01"));
    database.move_record(&closed, "closed", T0).unwrap();
    database.move_record(&cancelled, "cancelled", T0).unwrap();

    assert!(database.related_records(&source).unwrap().is_empty());
}

#[test]
fn records_linked_either_way_are_marked_as_linked() {
    let folder = TempDir::new().unwrap();
    let mut database = database(&folder);
    let source = create(&mut database, "incident", on_item("pg-main-01"));
    let target = create(&mut database, "incident", on_item("pg-main-01"));
    let pointing = create(&mut database, "problem", on_item("pg-main-01"));
    create(&mut database, "incident", on_item("pg-main-01"));
    database
        .add_link(&source, "relates_to", &target, T0)
        .unwrap();
    database
        .add_link(&pointing, "affects", &source, T0)
        .unwrap();

    let related = database.related_records(&source).unwrap();

    let linked: Vec<bool> = related.iter().map(|found| found.linked).collect();
    assert_eq!(keys(&related), ["INC-2", "INC-3", "PRB-1"]);
    assert_eq!(linked, [true, false, true]);
}

#[test]
fn a_record_sharing_nothing_has_no_related_records_and_an_unknown_one_is_refused() {
    let folder = TempDir::new().unwrap();
    let mut database = database(&folder);
    let bare = create(&mut database, "incident", NewRecord::new("", 0, "Bare"));
    create(&mut database, "incident", NewRecord::new("", 0, "Bare too"));

    assert!(database.related_records(&bare).unwrap().is_empty());
    let unknown = database.related_records("INC-9").unwrap_err();
    assert!(matches!(unknown, StorageError::UnknownRecord(name) if name == "INC-9"));
}
