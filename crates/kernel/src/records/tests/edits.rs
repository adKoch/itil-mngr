//! Field edits: one or several, checked together on the record they leave behind.

use super::*;
use crate::field::{FieldDefinition, FieldKind};

fn schema() -> Schema {
    Schema::new(&change_type(), &library()).unwrap()
}

/// The fixture change with a number field capped at 10.
fn schema_with_risk() -> Schema {
    let risk = FieldDefinition::new("risk", FieldKind::Number).with_max(10.0);
    Schema::new(&change_type().with_field(risk), &library()).unwrap()
}

fn scheduled_nine_to_ten() -> Record {
    let mut record = change_in_state("new");
    record
        .fields
        .insert("planned_start".into(), json!("2026-10-12T09:00:00Z"));
    record
        .fields
        .insert("planned_end".into(), json!("2026-10-12T10:00:00Z"));
    record
}

fn problem_fields(refusal: RecordError) -> Vec<String> {
    let RecordError::Invalid { problems } = refusal else {
        panic!("expected an invalid record, got {refusal:?}");
    };
    problems.into_iter().map(|problem| problem.field).collect()
}

#[test]
fn edits_valid_only_together_are_accepted_with_one_event_per_field() {
    let mut record = scheduled_nine_to_ten();
    let edits = vec![
        FieldEdit::set("planned_end", json!("2026-10-12T08:30:00Z")),
        FieldEdit::set("planned_start", json!("2026-10-12T08:00:00Z")),
    ];

    let events = schema().change_fields(&record, edits, T1).unwrap();
    events.iter().for_each(|event| record.apply(event));

    assert_eq!(events.len(), 2);
    assert_eq!(
        record.fields["planned_start"],
        json!("2026-10-12T08:00:00Z")
    );
    assert_eq!(record.fields["planned_end"], json!("2026-10-12T08:30:00Z"));
}

#[test]
fn a_refused_change_lists_the_problem_of_every_edit() {
    let record = scheduled_nine_to_ten();
    let edits = vec![
        FieldEdit::set("planned_end", json!("2026-10-12T08:30:00Z")),
        FieldEdit::set("risk", json!(11)),
    ];

    let refusal = schema_with_risk()
        .change_fields(&record, edits, T1)
        .unwrap_err();

    assert_eq!(problem_fields(refusal), ["planned_end", "risk"]);
}

#[test]
fn clearing_a_field_the_type_does_not_have_is_refused_naming_it() {
    let record = change_in_state("new");

    let refusal = schema().change_fields(&record, vec![FieldEdit::clear("nope")], T1);

    assert_eq!(problem_fields(refusal.unwrap_err()), ["nope"]);
}

#[test]
fn clearing_a_field_that_holds_no_value_gives_no_event() {
    let record = change_in_state("new");

    let event = schema().change_field(&record, FieldEdit::clear("assignee"), T1);

    assert_eq!(event.unwrap(), None);
}

#[test]
fn clearing_a_field_required_on_the_current_state_is_refused() {
    let record = with_backout_plan(change_in_state("authorize"));

    let refusal = schema().change_fields(&record, vec![FieldEdit::clear("backout_plan")], T1);

    assert_eq!(problem_fields(refusal.unwrap_err()), ["backout_plan"]);
}

#[test]
fn a_field_change_records_the_old_and_new_value() {
    let mut record = change_in_state("new");
    let first = FieldEdit::set("change_type", json!("normal"));
    let second = FieldEdit::set("change_type", json!("emergency"));

    for event in schema().change_fields(&record, vec![first], T1).unwrap() {
        record.apply(&event);
    }
    let events = schema().change_fields(&record, vec![second], T1).unwrap();

    let [RecordEvent::FieldChanged { from, to, .. }] = &events[..] else {
        panic!("expected one field change, got {events:?}");
    };
    assert_eq!(
        (from, to),
        (&Some(json!("normal")), &Some(json!("emergency")))
    );
}

#[test]
fn a_field_change_that_breaks_a_rule_is_refused() {
    let record = change_in_state("new");
    let edit = FieldEdit::set("change_type", json!("weird"));

    let refusal = schema().change_fields(&record, vec![edit], T1);

    assert!(matches!(refusal, Err(RecordError::Invalid { .. })));
}
