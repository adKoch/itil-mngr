use kernel::{BuiltinValue, FieldDefinition, FieldKind};
use serde_json::{Value, json};

use super::test_clock::warsaw_morning;
use super::{Assignment, read_assignments};

fn fields() -> Vec<FieldDefinition> {
    vec![
        FieldDefinition::new("planned_start", FieldKind::Datetime),
        FieldDefinition::new("windows", FieldKind::List(Box::new(FieldKind::Datetime))),
        FieldDefinition::new("summary", FieldKind::Text),
    ]
}

fn read_one(assignment: &str) -> Result<Assignment, Vec<String>> {
    let raw = vec![assignment.to_owned()];
    let mut read = read_assignments(&raw, &fields(), &warsaw_morning())
        .map_err(|failure| failure.problems())?;
    Ok(read.remove(0))
}

fn stored(assignment: &str) -> Value {
    match read_one(assignment).expect("the value is read") {
        Assignment::Field { value, .. } => value,
        Assignment::Builtin { text, .. } => Value::String(text),
    }
}

#[test]
fn a_typed_time_of_a_datetime_field_is_stored_as_the_utc_time_it_names() {
    assert_eq!(
        stored("planned_start=tomorrow 09:00"),
        json!("2026-11-19T08:00:00Z")
    );
    assert_eq!(stored("planned_start=+1d"), json!("2026-11-19T09:15:00Z"));
    assert_eq!(stored("planned_start=now"), json!("2026-11-18T09:15:00Z"));
    assert_eq!(
        stored("planned_start=2026-11-20T09:00"),
        json!("2026-11-20T08:00:00Z")
    );
}

#[test]
fn an_exact_time_is_stored_as_typed() {
    for exact in [
        "2026-11-20T09:00+01:00",
        "2026-11-01T12:00Z",
        "2026-11-01T12:00:00.5Z",
    ] {
        assert_eq!(stored(&format!("planned_start={exact}")), json!(exact));
    }
}

#[test]
fn each_item_of_a_list_of_datetimes_is_read_as_a_time() {
    assert_eq!(
        stored("windows=today 14:00, +2h"),
        json!(["2026-11-18T13:00:00Z", "2026-11-18T11:15:00Z"])
    );
}

#[test]
fn a_text_field_keeps_what_looks_like_a_time() {
    assert_eq!(stored("summary=+2h"), json!("+2h"));
}

#[test]
fn the_due_set_by_name_is_read_as_a_time() {
    let expected = Assignment::Builtin {
        value: BuiltinValue::Due,
        text: "2026-11-18T11:15:00Z".to_owned(),
    };
    assert_eq!(read_one("due=+2h"), Ok(expected));
}

#[test]
fn an_unreadable_time_names_the_field_the_input_and_the_forms_read() {
    let problems = read_one("planned_start=soon").expect_err("refused");

    assert_eq!(problems.len(), 1);
    assert!(problems[0].starts_with("planned_start: cannot read time \"soon\": give now, +2h"));
}
