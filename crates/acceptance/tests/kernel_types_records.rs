//! TSK-005: types, records and workflows, seen from outside the kernel crate.

mod support;

use kernel::{
    FieldDefinition, FieldEdit, FieldKind, NewRecord, Reason, Record, RecordError, RecordType,
    Schema, TypeCatalog, TypeError, Workflow,
};
use serde_json::json;
use support::{NOW, base_library, catalog_with_change, change_type};

fn change_schema() -> Schema {
    let (library, catalog) = catalog_with_change();
    Schema::new(catalog.get("change").unwrap(), &library).unwrap()
}

fn new_change(schema: &Schema) -> Record {
    schema
        .create(NewRecord::new("CHG-1", 1, "Patch the DB"), NOW)
        .unwrap()
}

fn record_in_state(schema: &Schema, state: &str, backout: bool) -> Record {
    let mut record = new_change(schema);
    record.state = state.to_owned();
    if backout {
        record
            .fields
            .insert("backout_plan".to_owned(), json!("roll back"));
    }
    record
}

fn field_names(record_type: &RecordType) -> Vec<String> {
    let fields = record_type.fields(&base_library()).unwrap();
    fields.into_iter().map(|field| field.name).collect()
}

#[test]
fn test_a_type_has_the_fields_of_its_traits_plus_its_own() {
    let names = field_names(&change_type());
    for expected in ["assignee", "planned_start", "planned_end", "change_type"] {
        assert!(
            names.contains(&expected.to_owned()),
            "{expected} in {names:?}"
        );
    }
}

#[test]
fn test_a_type_with_an_unknown_trait_is_refused() {
    let mut catalog = TypeCatalog::new();
    let record_type = change_type().with_trait("nonexistent");
    let error = catalog.add(record_type, &base_library()).unwrap_err();
    assert!(matches!(error, TypeError::UnknownTrait { .. }));
    assert!(catalog.types().is_empty());
}

#[test]
fn test_an_own_field_whose_name_is_taken_is_refused() {
    let mut catalog = TypeCatalog::new();
    let taken = change_type().with_field(FieldDefinition::new("assignee", FieldKind::Text));
    let error = catalog.add(taken, &base_library()).unwrap_err();
    assert!(error.to_string().contains("assignee"), "{error}");
}

#[test]
fn test_a_prefix_used_by_another_type_is_refused() {
    let (library, mut catalog) = catalog_with_change();
    let other = RecordType::new("chore", "Chore", "CHG", Workflow::chain(&["new"]));
    let error = catalog.add(other, &library).unwrap_err();
    assert!(matches!(error, TypeError::DuplicatePrefix { .. }));
}

#[test]
fn test_a_record_reports_a_bad_window_and_an_unknown_field_at_once() {
    let schema = change_schema();
    let mut record = new_change(&schema);
    record
        .fields
        .insert("planned_start".into(), json!("2026-11-02T10:00:00Z"));
    record
        .fields
        .insert("planned_end".into(), json!("2026-11-02T09:00:00Z"));
    record.fields.insert("no_such_field".into(), json!("x"));
    let problems = schema.problems(&record);
    let named = |field: &str| problems.iter().find(|problem| problem.field == field);
    assert!(matches!(
        named("planned_end").unwrap().reason,
        Reason::NotAfter { .. }
    ));
    assert_eq!(named("no_such_field").unwrap().reason, Reason::UnknownField);
    assert_eq!(problems.len(), 2);
}

#[test]
fn test_creating_a_record_with_an_invalid_value_is_refused() {
    let schema = change_schema();
    let draft = NewRecord::new("CHG-2", 2, "Bad").with_field("change_type", json!("weird"));
    let error = schema.create(draft, NOW).unwrap_err();
    assert!(matches!(error, RecordError::Invalid { .. }));
}

#[test]
fn test_a_new_record_starts_in_the_first_state() {
    assert_eq!(new_change(&change_schema()).state, "new");
}

#[test]
fn test_skipping_workflow_states_is_refused() {
    let schema = change_schema();
    let record = new_change(&schema);
    let error = schema.move_to(&record, "scheduled", NOW).unwrap_err();
    assert!(matches!(error, RecordError::TransitionNotAllowed { .. }));
}

#[test]
fn test_moving_backwards_is_refused_in_a_forward_chain() {
    let schema = change_schema();
    let record = record_in_state(&schema, "assess", false);
    assert!(schema.move_to(&record, "new", NOW).is_err());
}

#[test]
fn test_moving_to_a_state_that_requires_a_missing_field_is_refused_naming_it() {
    let schema = change_schema();
    let record = record_in_state(&schema, "assess", false);
    let error = schema.move_to(&record, "authorize", NOW).unwrap_err();
    assert!(error.to_string().contains("backout_plan"), "{error}");
}

#[test]
fn test_moving_with_the_required_field_present_is_accepted() {
    let schema = change_schema();
    let record = record_in_state(&schema, "assess", true);
    assert!(schema.move_to(&record, "authorize", NOW).is_ok());
}

#[test]
fn test_clearing_a_required_field_in_its_state_is_refused() {
    let schema = change_schema();
    let record = record_in_state(&schema, "authorize", true);
    let error = schema
        .change_field(&record, FieldEdit::clear("backout_plan"), NOW)
        .unwrap_err();
    assert!(error.to_string().contains("backout_plan"), "{error}");
}

#[test]
fn test_the_key_is_the_prefix_and_the_number() {
    assert_eq!(change_type().key_of(12), "CHG-12");
}
