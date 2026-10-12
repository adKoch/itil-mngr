//! A record's title, description and tags change with its fields as one change, kept across reopening.

mod support;

use kernel::{FieldEdit, RecordEdit};
use serde_json::json;
use support::*;
use tempfile::TempDir;

fn title_description_tags_and_a_field() -> Vec<RecordEdit> {
    vec![
        RecordEdit::Title("New".into()),
        RecordEdit::Description("Text".into()),
        RecordEdit::Tag("urgent".into()),
        RecordEdit::Field(FieldEdit::set("summary", json!("short"))),
    ]
}

#[test]
fn base_and_field_edits_are_saved_together_and_read_back_after_reopening() {
    let folder = TempDir::new().unwrap();
    let mut database = database_with_change_type(&folder);
    let created = create_change(&mut database, "Old");

    database
        .change_record("CHG-1", title_description_tags_and_a_field(), T1)
        .unwrap();
    drop(database);

    let reopened = open(&folder);
    let saved = reopened.record(&created.id).unwrap();
    assert_eq!(
        (saved.title.as_str(), saved.description.as_str()),
        ("New", "Text")
    );
    assert_eq!(saved.tags, ["urgent"]);
    assert_eq!(saved.fields["summary"], json!("short"));
    let events = reopened.events_of(&created.id).unwrap();
    let kinds: Vec<&str> = events.iter().map(|event| event.kind()).collect();
    let expected = [
        "created",
        "title_changed",
        "description_changed",
        "tagged",
        "field_changed",
    ];
    assert_eq!(kinds, expected);
}

#[test]
fn a_title_change_with_a_refused_field_edit_saves_nothing_and_names_both() {
    let folder = TempDir::new().unwrap();
    let mut database = database_with_change_type(&folder);
    let kept = create_change(&mut database, "Kept");
    let edits = vec![
        RecordEdit::Title(" ".into()),
        RecordEdit::Tag("urgent".into()),
        RecordEdit::Field(FieldEdit::clear("nope")),
    ];

    let refusal = database
        .change_record("CHG-1", edits, T1)
        .unwrap_err()
        .to_string();

    assert!(
        refusal.contains("title") && refusal.contains("nope"),
        "{refusal}"
    );
    assert_eq!(database.record(&kept.id).unwrap(), kept);
    assert_eq!(database.events_of(&kept.id).unwrap().len(), 1);
}
