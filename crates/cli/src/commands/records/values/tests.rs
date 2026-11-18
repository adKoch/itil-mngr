use kernel::{BuiltinEdit, BuiltinValue, FieldDefinition, FieldEdit, FieldKind, RecordEdit};
use serde_json::{Value, json};

use super::test_clock::warsaw_morning;
use super::{Assignment, clear_edit, read_assignments, read_each_assignment};

fn fields() -> Vec<FieldDefinition> {
    vec![
        FieldDefinition::new("cost", FieldKind::Number),
        FieldDefinition::new("urgent", FieldKind::Bool),
        FieldDefinition::new("scores", FieldKind::List(Box::new(FieldKind::Number))),
        FieldDefinition::new("summary", FieldKind::Text),
    ]
}

fn read(raw: &[&str]) -> Result<Vec<Value>, Vec<String>> {
    let raw: Vec<String> = raw.iter().map(ToString::to_string).collect();
    read_assignments(&raw, &fields(), &warsaw_morning())
        .map(|all| all.into_iter().map(value_of).collect())
        .map_err(|failure| failure.problems())
}

fn value_of(assignment: Assignment) -> Value {
    match assignment {
        Assignment::Field { value, .. } => value,
        Assignment::Builtin { text, .. } => Value::String(text),
    }
}

#[test]
fn values_are_read_by_the_kind_of_their_field() {
    let values = read(&["cost=12.5", "urgent=true", "scores=1, 2", "summary=a=b"]).unwrap();

    assert_eq!(
        values,
        vec![json!(12.5), json!(true), json!([1, 2]), json!("a=b")]
    );
}

#[test]
fn a_whole_number_stays_whole() {
    assert_eq!(read(&["cost=3"]).unwrap(), vec![json!(3)]);
}

#[test]
fn an_empty_list_is_written_without_items() {
    assert_eq!(read(&["scores="]).unwrap(), vec![json!([])]);
}

#[test]
fn every_unreadable_assignment_is_listed() {
    let problems = read(&["cost=much", "urgent=maybe", "nothing"]).unwrap_err();

    assert_eq!(problems.len(), 3);
    assert!(problems[0].starts_with("cost:"));
    assert!(problems[2].contains("name=value"));
}

#[test]
fn an_unknown_field_is_passed_on_as_text_for_the_kernel_to_refuse() {
    assert_eq!(read(&["other=x"]).unwrap(), vec![json!("x")]);
}

#[test]
fn each_assignment_is_either_read_or_described() {
    let raw: Vec<String> = ["cost=1", "urgent=maybe", "colour"]
        .iter()
        .map(ToString::to_string)
        .collect();

    let read = read_each_assignment(&raw, &fields(), &warsaw_morning());

    assert_eq!(read.readable.len(), 1);
    assert_eq!(
        read.unreadable,
        [
            "urgent: \"maybe\" is not true or false",
            "\"colour\" is not written name=value"
        ]
    );
}

#[test]
fn a_built_in_value_name_no_field_has_sets_the_built_in_value_as_text() {
    let raw = vec!["due=2026-11-01T12:00Z".to_owned()];

    let read = read_assignments(&raw, &fields(), &warsaw_morning()).unwrap();

    let expected = Assignment::Builtin {
        value: BuiltinValue::Due,
        text: "2026-11-01T12:00Z".to_owned(),
    };
    assert_eq!(read, [expected]);
}

#[test]
fn a_field_named_like_a_built_in_value_stays_a_field() {
    let mut fields = fields();
    fields.push(FieldDefinition::new("assignee", FieldKind::UserReference));
    let raw = vec!["assignee=adam".to_owned()];

    let read = read_assignments(&raw, &fields, &warsaw_morning()).unwrap();

    let expected = Assignment::Field {
        field: "assignee".to_owned(),
        value: json!("adam"),
    };
    assert_eq!(read, [expected]);
    let cleared = RecordEdit::Field(FieldEdit::clear("assignee"));
    assert_eq!(clear_edit("assignee", &fields), cleared);
}

#[test]
fn clearing_a_built_in_value_name_no_field_has_clears_the_built_in_value() {
    let cleared = RecordEdit::Builtin(BuiltinEdit::clear(BuiltinValue::Group));

    assert_eq!(clear_edit("assignment_group", &fields()), cleared);
}
