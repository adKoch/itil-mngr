use serde_json::json;

use crate::fixtures::{catalog_with_change, change_type, library};
use crate::problem::Reason;

use super::*;

const T0: &str = "2026-10-11T09:00:00Z";
const T1: &str = "2026-10-11T10:00:00Z";

fn new_change() -> NewRecord {
    NewRecord::new("id-1", 12, "Upgrade the router")
}

fn change_in_state(state: &str) -> Record {
    let schema = Schema::new(&change_type(), &library()).unwrap();
    let mut record = schema.create(new_change(), T0).unwrap();
    record.state = state.to_owned();
    record
}

fn with_backout_plan(mut record: Record) -> Record {
    record.fields.insert("backout_plan".into(), json!("revert"));
    record
}

#[test]
fn a_record_gets_its_initial_state_and_the_given_time() {
    let (library, catalog) = catalog_with_change();
    let schema = Schema::new(catalog.get("change").unwrap(), &library).unwrap();

    let record = schema.create(new_change(), T0).unwrap();

    assert_eq!(record.state, "new");
    assert_eq!(
        (record.created_at.as_str(), record.updated_at.as_str()),
        (T0, T0)
    );
    assert_eq!(record.type_key, "change");
}

#[test]
fn validation_reports_a_reversed_window_and_a_field_no_trait_has() {
    let record_type = change_type();
    let schema = Schema::new(&record_type, &library()).unwrap();
    let new = new_change()
        .with_field("planned_start", json!("2026-10-12T10:00:00Z"))
        .with_field("planned_end", json!("2026-10-12T09:00:00Z"))
        .with_field("colour", json!("red"));

    let RecordError::Invalid { problems } = schema.create(new, T0).unwrap_err() else {
        panic!("expected an invalid record");
    };

    let reported: Vec<_> = problems
        .iter()
        .map(|problem| problem.field.as_str())
        .collect();
    assert_eq!(reported, ["planned_end", "colour"]);
    assert_eq!(problems[1].reason, Reason::UnknownField);
}

#[test]
fn a_move_the_workflow_does_not_allow_is_refused() {
    let schema = Schema::new(&change_type(), &library()).unwrap();
    let record = with_backout_plan(change_in_state("new"));

    let refusal = schema.move_to(&record, "scheduled", T1).unwrap_err();

    assert_eq!(
        refusal,
        RecordError::TransitionNotAllowed {
            from: "new".into(),
            to: "scheduled".into()
        }
    );
}

#[test]
fn a_move_without_the_field_required_on_the_state_is_refused_naming_it() {
    let schema = Schema::new(&change_type(), &library()).unwrap();
    let record = change_in_state("assess");

    let refusal = schema.move_to(&record, "authorize", T1).unwrap_err();

    assert!(refusal.to_string().contains("backout_plan"));
}

#[test]
fn a_move_with_the_required_field_is_an_event_that_replays_onto_the_record() {
    let schema = Schema::new(&change_type(), &library()).unwrap();
    let mut record = with_backout_plan(change_in_state("assess"));

    let event = schema.move_to(&record, "authorize", T1).unwrap();
    record.apply(&event);

    assert_eq!(
        (record.state.as_str(), record.updated_at.as_str()),
        ("authorize", T1)
    );
}

#[test]
fn clearing_a_field_required_on_the_current_state_is_refused() {
    let schema = Schema::new(&change_type(), &library()).unwrap();
    let record = with_backout_plan(change_in_state("authorize"));

    let refusal = schema.change_field(&record, FieldEdit::clear("backout_plan"), T1);

    assert!(refusal.unwrap_err().to_string().contains("backout_plan"));
}

#[test]
fn a_field_change_records_the_old_and_new_value() {
    let schema = Schema::new(&change_type(), &library()).unwrap();
    let mut record = change_in_state("new");
    let first = FieldEdit::set("change_type", json!("normal"));
    let second = FieldEdit::set("change_type", json!("emergency"));

    record.apply(&schema.change_field(&record, first, T1).unwrap());
    let event = schema.change_field(&record, second, T1).unwrap();

    let RecordEvent::FieldChanged { from, to, .. } = event else {
        panic!("expected a field change");
    };
    assert_eq!(
        (from, to),
        (Some(json!("normal")), Some(json!("emergency")))
    );
}

#[test]
fn a_field_change_that_breaks_a_rule_is_refused() {
    let schema = Schema::new(&change_type(), &library()).unwrap();
    let record = change_in_state("new");

    let refusal = schema.change_field(&record, FieldEdit::set("change_type", json!("weird")), T1);

    assert!(matches!(refusal, Err(RecordError::Invalid { .. })));
}

#[test]
fn the_key_is_the_prefix_and_the_number() {
    let record = change_in_state("new");

    assert_eq!(record.key, change_type().key_of(record.number));
    assert_eq!(record.key, "CHG-12");
    assert_eq!(record.id, "id-1");
}

#[test]
fn clearing_events_keep_the_values_and_applying_them_removes_the_fields() {
    let mut record = with_backout_plan(change_in_state("new"));
    let fields = ["backout_plan".to_owned(), "assignee".to_owned()];

    let events = record.clearing_events(&fields, "planned_window", T1);

    assert_eq!(events.len(), 1);
    assert_eq!(events[0].kind(), "field_cleared");
    events.iter().for_each(|event| record.apply(event));
    assert!(record.fields.is_empty());
    assert_eq!(record.updated_at, T1);
}

#[test]
fn an_event_survives_a_serde_round_trip() {
    let event = change_in_state("new").creation_event();

    let json = serde_json::to_string(&event).unwrap();

    assert_eq!(serde_json::from_str::<RecordEvent>(&json).unwrap(), event);
}
