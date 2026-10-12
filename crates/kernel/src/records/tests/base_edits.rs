//! Edits of the base record: title, description and tags, alone or with field edits.

use super::*;

fn schema() -> Schema {
    Schema::new(&change_type(), &library()).unwrap()
}

fn tagged(tags: &[&str]) -> Record {
    let mut record = change_in_state("new");
    record.tags = tags.iter().map(|tag| (*tag).to_owned()).collect();
    record
}

fn change(record: &mut Record, edits: Vec<RecordEdit>) -> Vec<RecordEvent> {
    let events = schema().change_record(record, edits, T1).unwrap();
    events.iter().for_each(|event| record.apply(event));
    events
}

#[test]
fn a_title_and_description_change_records_the_old_and_new_text() {
    let mut record = change_in_state("new");
    let edits = vec![
        RecordEdit::Title("New".into()),
        RecordEdit::Description("Text".into()),
    ];

    let events = change(&mut record, edits);

    let expected = [
        RecordEvent::TitleChanged {
            id: "id-1".into(),
            from: "Upgrade the router".into(),
            to: "New".into(),
            at: T1.into(),
        },
        RecordEvent::DescriptionChanged {
            id: "id-1".into(),
            from: String::new(),
            to: "Text".into(),
            at: T1.into(),
        },
    ];
    assert_eq!(events, expected);
    assert_eq!(
        (record.title.as_str(), record.description.as_str()),
        ("New", "Text")
    );
    assert_eq!(record.updated_at, T1);
}

#[test]
fn tags_are_added_and_removed_and_an_edit_that_changes_nothing_has_no_event() {
    let mut record = tagged(&["old", "urgent"]);
    let edits = vec![
        RecordEdit::Tag("urgent".into()),
        RecordEdit::Tag("network".into()),
        RecordEdit::Untag("old".into()),
        RecordEdit::Untag("never".into()),
    ];

    let events = change(&mut record, edits);

    let kinds: Vec<&str> = events.iter().map(RecordEvent::kind).collect();
    assert_eq!(kinds, ["tagged", "untagged"]);
    assert_eq!(record.tags, ["urgent", "network"]);
}

#[test]
fn a_new_record_holds_a_repeated_tag_once_in_the_order_first_given() {
    let mut new = new_change();
    new.tags = vec!["a".into(), "a".into(), "b".into(), "a".into()];

    let record = schema().create(new, T0).unwrap();

    assert_eq!(record.tags, ["a", "b"]);
}

#[test]
fn a_record_stored_with_a_repeated_tag_can_still_be_changed() {
    let mut record = tagged(&["a", "a", "b"]);

    let events = change(&mut record, vec![RecordEdit::Untag("a".into())]);

    assert_eq!(events.len(), 1);
    assert_eq!(record.tags, ["b"]);
}

#[test]
fn an_empty_or_blank_title_is_refused() {
    for title in ["", "  "] {
        let refusal = schema().change_record(
            &change_in_state("new"),
            vec![RecordEdit::Title(title.into())],
            T1,
        );

        let expected = vec![Problem::new("title", Reason::Required)];
        assert_eq!(refusal, Err(RecordError::Invalid { problems: expected }));
    }
}

#[test]
fn a_title_change_with_a_refused_field_lists_both_problems() {
    let edits = vec![
        RecordEdit::Title(" ".into()),
        RecordEdit::Field(FieldEdit::set("change_type", json!("weird"))),
    ];

    let refusal = schema().change_record(&change_in_state("new"), edits, T1);

    let Err(RecordError::Invalid { problems }) = refusal else {
        panic!("expected a refusal, got {refusal:?}");
    };
    let fields: Vec<&str> = problems
        .iter()
        .map(|problem| problem.field.as_str())
        .collect();
    assert_eq!(fields, ["title", "change_type"]);
}

#[test]
fn an_empty_or_blank_tag_is_refused_on_create_and_on_change() {
    let expected = Err(RecordError::Invalid {
        problems: vec![Problem::new("tag", Reason::Required)],
    });

    for tag in ["", " "] {
        let mut new = new_change();
        new.tags = vec!["ok".into(), tag.into()];
        assert_eq!(schema().create(new, T0).map(|_| ()), expected);
        for edit in [RecordEdit::Tag(tag.into()), RecordEdit::Untag(tag.into())] {
            let refusal = schema().change_record(&change_in_state("new"), vec![edit], T1);
            assert_eq!(refusal.map(|_| ()), expected);
        }
    }
}

#[test]
fn a_record_saved_with_a_blank_title_can_still_change_a_field() {
    let mut record = change_in_state("new");
    record.title = String::new();
    let edit = FieldEdit::set("change_type", json!("normal"));

    let events = schema().change_fields(&record, vec![edit], T1).unwrap();

    assert_eq!(events.len(), 1);
}

#[test]
fn base_record_events_read_back_as_written_and_refuse_unknown_keys() {
    let mut record = tagged(&["old"]);
    let edits = vec![
        RecordEdit::Title("New".into()),
        RecordEdit::Description("Text".into()),
        RecordEdit::Tag("urgent".into()),
        RecordEdit::Untag("old".into()),
    ];

    for event in change(&mut record, edits) {
        let mut json = serde_json::to_value(&event).unwrap();
        assert_eq!(
            serde_json::from_value::<RecordEvent>(json.clone()).unwrap(),
            event
        );
        json["colour"] = json!("red");
        assert!(serde_json::from_value::<RecordEvent>(json).is_err());
    }
}
