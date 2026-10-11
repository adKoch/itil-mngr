mod support;

use kernel::{
    FieldDefinition, FieldEdit, FieldKind, NewRecord, Record, RecordType, Trait, Workflow,
};
use serde_json::json;
use storage::Database;
use support::*;
use tempfile::TempDir;

const NINE: &str = "2026-10-12T09:00:00Z";
const TEN: &str = "2026-10-12T10:00:00Z";

/// A change with a planned window (the end after the start) and a risk of at most 10.
fn database_with_planned_change(folder: &TempDir) -> (Database, Record) {
    let mut database = open(folder);
    database.add_trait(planned_window(), T0).unwrap();
    database.add_type(planned_change_type(), T0).unwrap();
    let draft = NewRecord::new("", 0, "Upgrade")
        .with_field("planned_start", json!(NINE))
        .with_field("planned_end", json!(TEN));
    let record = database.create_record("change", draft, T0).unwrap();
    (database, record)
}

fn planned_window() -> Trait {
    Trait::new("planned_window", "Planned window")
        .with_field(FieldDefinition::new("planned_start", FieldKind::Datetime))
        .with_field(FieldDefinition::new("planned_end", FieldKind::Datetime).after("planned_start"))
}

fn planned_change_type() -> RecordType {
    let risk = FieldDefinition::new("risk", FieldKind::Number).with_max(10.0);
    RecordType::new(
        "change",
        "Change",
        "CHG",
        Workflow::chain(&["new", "closed"]),
    )
    .with_trait("planned_window")
    .with_field(risk)
}

#[test]
fn edits_valid_only_together_are_saved_together_with_one_event_each() {
    let folder = TempDir::new().unwrap();
    let (mut database, record) = database_with_planned_change(&folder);
    let edits = vec![
        FieldEdit::set("planned_end", json!("2026-10-12T08:30:00Z")),
        FieldEdit::set("planned_start", json!("2026-10-12T08:00:00Z")),
    ];

    database.change_fields("CHG-1", edits, T1).unwrap();

    let saved = database.record(&record.id).unwrap();
    assert_eq!(saved.fields["planned_start"], json!("2026-10-12T08:00:00Z"));
    assert_eq!(saved.fields["planned_end"], json!("2026-10-12T08:30:00Z"));
    let kinds: Vec<&str> = database
        .events_of(&record.id)
        .unwrap()
        .iter()
        .map(|event| event.kind())
        .collect();
    assert_eq!(kinds, ["created", "field_changed", "field_changed"]);
}

#[test]
fn a_refused_change_lists_every_problem_and_saves_nothing() {
    let folder = TempDir::new().unwrap();
    let (mut database, record) = database_with_planned_change(&folder);
    let edits = vec![
        FieldEdit::set("planned_end", json!("2026-10-12T08:30:00Z")),
        FieldEdit::set("risk", json!(11)),
    ];

    let refusal = database
        .change_fields("CHG-1", edits, T1)
        .unwrap_err()
        .to_string();

    assert!(
        refusal.contains("planned_end") && refusal.contains("risk"),
        "{refusal}"
    );
    assert_eq!(database.record(&record.id).unwrap(), record);
    assert_eq!(database.events_of(&record.id).unwrap().len(), 1);
}

#[test]
fn clearing_a_field_the_type_does_not_have_is_refused_naming_it() {
    let folder = TempDir::new().unwrap();
    let mut database = database_with_change_type(&folder);
    let kept = create_change(&mut database, "Kept");

    let refusal = database.change_field("CHG-1", FieldEdit::clear("nope"), T1);

    assert!(refusal.unwrap_err().to_string().contains("nope"));
    assert_eq!(database.record(&kept.id).unwrap(), kept);
    assert_eq!(database.events_of(&kept.id).unwrap().len(), 1);
}

#[test]
fn clearing_a_field_that_holds_no_value_changes_nothing_and_logs_nothing() {
    let folder = TempDir::new().unwrap();
    let mut database = database_with_change_type(&folder);
    let kept = create_change(&mut database, "Kept");

    let event = database.change_field("CHG-1", FieldEdit::clear("summary"), T1);

    assert_eq!(event.unwrap(), None);
    assert_eq!(database.record(&kept.id).unwrap(), kept);
    assert_eq!(database.events_of(&kept.id).unwrap().len(), 1);
}
