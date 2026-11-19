use serde_json::json;

use crate::field::{FieldDefinition, FieldKind};
use crate::records::Record;
use crate::traits::{Trait, TraitLibrary};
use crate::types::{RecordType, StateCategory, TypeCatalog, Workflow};

use super::*;

mod rules;

fn booking_rule() -> ExclusiveWindow {
    ExclusiveWindow::new(&["resource"], "start", "end")
}

fn booking() -> Trait {
    Trait::new("booking", "Booking")
        .with_field(FieldDefinition::new("resource", FieldKind::Text))
        .with_field(FieldDefinition::new("start", FieldKind::Datetime))
        .with_field(FieldDefinition::new("end", FieldKind::Datetime))
        .with_exclusive(booking_rule())
}

/// One state per category, named after it.
fn reservation_type() -> RecordType {
    let names = StateCategory::ALL.map(StateCategory::name);
    let workflow = StateCategory::ALL
        .into_iter()
        .fold(Workflow::chain(&names), |workflow, category| {
            workflow.with_category(category.name(), category)
        });
    RecordType::new("reservation", "Reservation", "RSV", workflow).with_trait("booking")
}

fn catalog() -> TypeCatalog {
    let mut library = TraitLibrary::new();
    library.add_custom(booking()).unwrap();
    let mut catalog = TypeCatalog::new();
    catalog.add(reservation_type(), &library).unwrap();
    catalog
}

/// A reservation of `resource` on 2026-11-18 from `start` to `end` (`HH:MM`, UTC), in state `state`.
fn reservation(id: &str, resource: &str, (start, end): (&str, &str), state: &str) -> Record {
    let at = |time: &str| json!(format!("2026-11-18T{time}:00Z"));
    let fields = json!({ "resource": resource, "start": at(start), "end": at(end) });
    Record {
        id: id.to_owned(),
        key: format!("RSV-{id}"),
        type_key: "reservation".to_owned(),
        number: 1,
        title: "Reserve".to_owned(),
        description: String::new(),
        state: state.to_owned(),
        created_at: "2026-11-18T09:00:00Z".to_owned(),
        updated_at: "2026-11-18T09:00:00Z".to_owned(),
        tags: Vec::new(),
        fields: fields.as_object().cloned().unwrap(),
        builtin: Box::default(),
    }
}

fn held_db3() -> Vec<Record> {
    vec![reservation("held", "DB-3", ("10:00", "12:00"), "active")]
}

fn conflicting_ids(record: &Record, others: &[Record]) -> Vec<String> {
    let conflicts = booking_rule().conflicts(record, others, &catalog());
    conflicts.iter().map(|found| found.id.clone()).collect()
}

#[test]
fn an_overlapping_window_for_the_same_key_conflicts() {
    let asked = reservation("asked", "DB-3", ("11:00", "13:00"), "new");

    assert_eq!(conflicting_ids(&asked, &held_db3()), ["held"]);
}

#[test]
fn a_window_starting_where_the_other_ends_does_not_conflict() {
    let asked = reservation("asked", "DB-3", ("12:00", "13:00"), "new");

    assert!(conflicting_ids(&asked, &held_db3()).is_empty());
}

#[test]
fn a_window_inside_the_other_conflicts() {
    let asked = reservation("asked", "DB-3", ("10:30", "11:00"), "new");

    assert_eq!(conflicting_ids(&asked, &held_db3()), ["held"]);
}

#[test]
fn an_overlapping_window_for_another_key_does_not_conflict() {
    let asked = reservation("asked", "DB-4", ("11:00", "13:00"), "new");

    assert!(conflicting_ids(&asked, &held_db3()).is_empty());
}

#[test]
fn records_in_a_done_or_cancelled_state_do_not_count() {
    let asked = reservation("asked", "DB-3", ("11:00", "13:00"), "new");
    let closed =
        ["done", "cancelled"].map(|state| reservation(state, "DB-3", ("10:00", "12:00"), state));

    assert!(conflicting_ids(&asked, &closed).is_empty());
}

#[test]
fn a_waiting_record_neither_holds_nor_asks_for_a_window() {
    let waiting = reservation("waiting", "DB-3", ("11:00", "13:00"), "waiting");
    let both = [held_db3(), vec![waiting.clone()]].concat();

    assert!(conflicting_ids(&waiting, &held_db3()).is_empty());
    assert_eq!(conflicting_ids(&held_db3()[0], &both), Vec::<String>::new());
}

#[test]
fn the_record_itself_is_not_its_own_conflict() {
    let moved = reservation("held", "DB-3", ("11:00", "13:00"), "active");

    assert!(conflicting_ids(&moved, &held_db3()).is_empty());
}

#[test]
fn a_record_without_a_key_value_or_a_time_holds_no_window() {
    let mut keyless = reservation("asked", "DB-3", ("11:00", "13:00"), "new");
    keyless
        .fields
        .insert("resource".into(), serde_json::Value::Null);
    let mut endless = reservation("asked", "DB-3", ("11:00", "13:00"), "new");
    endless.fields.remove("end");

    assert!(conflicting_ids(&keyless, &held_db3()).is_empty());
    assert!(conflicting_ids(&endless, &held_db3()).is_empty());
}

#[test]
fn every_overlapping_record_is_named() {
    let others = [
        held_db3(),
        vec![reservation("later", "DB-3", ("12:30", "14:00"), "new")],
    ]
    .concat();
    let asked = reservation("asked", "DB-3", ("11:00", "13:00"), "new");

    assert_eq!(conflicting_ids(&asked, &others), ["held", "later"]);
}
