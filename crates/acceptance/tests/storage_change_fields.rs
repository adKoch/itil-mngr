//! TSK-017 through the storage crate: several field changes as one change, listing, clearing.

mod support;

use kernel::{FieldEdit, NewRecord, RecordEvent};
use serde_json::json;
use storage::{Database, StorageError};
use support::{NOW, workspace_with_types};

fn change(database: &mut Database, title: &str) -> String {
    let new = NewRecord::new("ignored", 0, title)
        .with_field("change_type", json!("normal"))
        .with_field("planned_start", json!("2026-11-02T09:00:00Z"))
        .with_field("planned_end", json!("2026-11-02T10:00:00Z"));
    database.create_record("change", new, NOW).unwrap().key
}

fn edits() -> Vec<FieldEdit> {
    vec![
        FieldEdit::set("planned_end", json!("2026-11-02T08:30:00Z")),
        FieldEdit::set("planned_start", json!("2026-11-02T08:00:00Z")),
    ]
}

#[test]
fn changes_valid_only_together_are_accepted_with_one_event_per_field() {
    let mut workspace = workspace_with_types();
    let key = change(&mut workspace.database, "Window");
    let before = workspace.database.events_of(&key).unwrap().len();
    let events = workspace
        .database
        .change_fields(&key, edits(), NOW)
        .unwrap();
    assert_eq!(events.len(), 2);
    let record = workspace.database.record(&key).unwrap();
    assert_eq!(record.fields["planned_end"], json!("2026-11-02T08:30:00Z"));
    assert_eq!(
        record.fields["planned_start"],
        json!("2026-11-02T08:00:00Z")
    );
    assert_eq!(
        workspace.database.events_of(&key).unwrap().len(),
        before + 2
    );
}

#[test]
fn a_refused_change_lists_every_problem_and_saves_nothing() {
    let mut workspace = workspace_with_types();
    let key = change(&mut workspace.database, "Window");
    let record_before = workspace.database.record(&key).unwrap();
    let log_before = workspace.database.events_of(&key).unwrap();
    let bad = vec![
        FieldEdit::set("planned_end", json!("2026-11-02T07:00:00Z")),
        FieldEdit::set("change_type", json!("not-a-choice")),
    ];
    let refused = workspace
        .database
        .change_fields(&key, bad, NOW)
        .unwrap_err();
    let text = refused.to_string();
    assert!(
        text.contains("planned_end") && text.contains("change_type"),
        "{text}"
    );
    assert_eq!(workspace.database.record(&key).unwrap(), record_before);
    assert_eq!(workspace.database.events_of(&key).unwrap(), log_before);
}

#[test]
fn records_are_listed_in_key_order_with_a_gap_from_a_refused_creation() {
    let mut workspace = workspace_with_types();
    let first = change(&mut workspace.database, "one");
    let refused = NewRecord::new("ignored", 0, "two").with_field("change_type", json!("bogus"));
    workspace
        .database
        .create_record("change", refused, NOW)
        .unwrap_err();
    for index in 3..=11 {
        change(&mut workspace.database, &format!("c{index}"));
    }
    let release = NewRecord::new("ignored", 0, "rel");
    workspace
        .database
        .create_record("release", release, NOW)
        .unwrap();
    let keys = |records: Vec<kernel::Record>| -> Vec<String> {
        records.into_iter().map(|record| record.key).collect()
    };
    let changes = keys(workspace.database.records_of_type("change").unwrap());
    assert_eq!(changes.first().map(String::as_str), Some(first.as_str()));
    assert_eq!(changes.len(), 10, "{changes:?}");
    let numbers: Vec<u32> = changes
        .iter()
        .map(|key| key.trim_start_matches("CHG-").parse().unwrap())
        .collect();
    let mut sorted = numbers.clone();
    sorted.sort_unstable();
    assert_eq!(numbers, sorted, "numeric order, CHG-10 after CHG-9");
    let all = keys(workspace.database.all_records().unwrap());
    assert_eq!(all.len(), 11);
    assert!(all.iter().any(|key| key.starts_with("REL-")));
    assert!(matches!(
        workspace.database.records_of_type("nope"),
        Err(StorageError::UnknownType(_))
    ));
}

#[test]
fn clearing_an_unknown_field_is_refused_and_clearing_an_empty_one_logs_nothing() {
    let mut workspace = workspace_with_types();
    let key = change(&mut workspace.database, "Window");
    let refused = workspace
        .database
        .change_fields(&key, vec![FieldEdit::clear("no_such_field")], NOW)
        .unwrap_err();
    assert!(refused.to_string().contains("no_such_field"), "{refused}");
    let log_before = workspace.database.events_of(&key).unwrap();
    let events = workspace
        .database
        .change_fields(&key, vec![FieldEdit::clear("backout_plan")], NOW)
        .unwrap();
    assert!(events.is_empty());
    assert_eq!(workspace.database.events_of(&key).unwrap(), log_before);
    let kinds: Vec<&str> = log_before.iter().map(RecordEvent::kind).collect();
    assert_eq!(kinds, ["created"]);
}
