//! TSK-002: field kinds and declared validation, seen from outside the kernel crate.

mod support;

use kernel::{FieldDefinition, FieldKind, Problem, Reason, validate};
use serde_json::{Value, json};
use support::values;

fn one_field(kind: FieldKind) -> FieldDefinition {
    FieldDefinition::new("subject", kind)
}

fn problems_of(definition: FieldDefinition, value: Value) -> Vec<Problem> {
    validate(&[definition], &values(&[("subject", value)]))
}

fn list_of(kind: FieldKind) -> FieldKind {
    FieldKind::List(Box::new(kind))
}

#[test]
fn test_a_value_of_each_kind_is_accepted() {
    let enum_field = one_field(FieldKind::Enum).with_values(&["low", "high"]);
    let accepted = [
        (one_field(FieldKind::Text), json!("hello")),
        (one_field(FieldKind::Markdown), json!("# heading")),
        (one_field(FieldKind::Number), json!(2.5)),
        (one_field(FieldKind::Bool), json!(false)),
        (
            one_field(FieldKind::Datetime),
            json!("2026-11-02T10:00:00Z"),
        ),
        (enum_field, json!("low")),
        (one_field(FieldKind::UserReference), json!("alice")),
        (one_field(FieldKind::RecordReference), json!("CHG-1")),
        (one_field(list_of(FieldKind::Number)), json!([1, 2, 3])),
        (one_field(list_of(FieldKind::RecordReference)), json!([])),
    ];
    for (definition, value) in accepted {
        let kind = definition.kind.to_string();
        assert_eq!(problems_of(definition, value), vec![], "kind {kind}");
    }
}

#[test]
fn test_a_datetime_that_is_not_a_date_names_field_and_expected_kind() {
    let definition = FieldDefinition::new("planned_start", FieldKind::Datetime);
    let found = validate(
        &[definition],
        &values(&[("planned_start", json!("next tuesday"))]),
    );
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].field, "planned_start");
    assert_eq!(
        found[0].reason,
        Reason::WrongKind {
            expected: FieldKind::Datetime
        }
    );
    assert!(found[0].to_string().contains("datetime"));
}

#[test]
fn test_wrong_kinds_are_refused_for_every_other_kind_too() {
    assert_eq!(
        problems_of(one_field(FieldKind::Number), json!("3")).len(),
        1
    );
    assert_eq!(
        problems_of(one_field(FieldKind::Bool), json!("true")).len(),
        1
    );
    assert_eq!(problems_of(one_field(FieldKind::Text), json!(5)).len(), 1);
    assert_eq!(
        problems_of(one_field(list_of(FieldKind::Number)), json!("1")).len(),
        1
    );
    assert_eq!(
        problems_of(one_field(list_of(FieldKind::Number)), json!([1, "x"])).len(),
        1
    );
}

#[test]
fn test_every_failed_declared_check_is_reported_with_its_field() {
    let risk =
        FieldDefinition::new("risk", FieldKind::Enum).with_values(&["low", "moderate", "high"]);
    let impact = FieldDefinition::new("impact", FieldKind::Number)
        .with_min(1.0)
        .with_max(3.0);
    let given = values(&[("risk", json!("extreme")), ("impact", json!(5))]);
    let found = validate(&[risk, impact], &given);
    assert_eq!(found.len(), 2);
    assert_eq!(found[0].field, "risk");
    assert!(matches!(found[0].reason, Reason::NotAllowed { .. }));
    assert_eq!(found[1].field, "impact");
    assert_eq!(found[1].reason, Reason::AboveMax { max: 3.0 });
}

#[test]
fn test_a_number_below_the_minimum_is_refused() {
    let impact = one_field(FieldKind::Number).with_min(1.0);
    let found = problems_of(impact, json!(0));
    assert_eq!(found[0].reason, Reason::BelowMin { min: 1.0 });
}

fn start_and_end(start: &str, end: &str) -> Vec<Problem> {
    let definitions = [
        FieldDefinition::new("planned_start", FieldKind::Datetime),
        FieldDefinition::new("planned_end", FieldKind::Datetime).after("planned_start"),
    ];
    let given = values(&[("planned_start", json!(start)), ("planned_end", json!(end))]);
    validate(&definitions, &given)
}

#[test]
fn test_an_end_before_its_start_is_refused_naming_both_fields() {
    let found = start_and_end("2026-11-02T10:00Z", "2026-11-02T09:00Z");
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].field, "planned_end");
    assert_eq!(
        found[0].reason,
        Reason::NotAfter {
            other_field: "planned_start".to_owned()
        }
    );
}

#[test]
fn test_an_end_equal_to_its_start_is_refused_and_a_later_end_is_accepted() {
    assert_eq!(
        start_and_end("2026-11-02T10:00Z", "2026-11-02T10:00Z").len(),
        1
    );
    assert_eq!(
        start_and_end("2026-11-02T10:00Z", "2026-11-02T10:01Z"),
        vec![]
    );
}

#[test]
fn test_times_in_different_offsets_are_compared_as_moments() {
    let found = start_and_end("2026-11-02T10:00:00Z", "2026-11-02T10:30:00+02:00");
    assert_eq!(found.len(), 1);
}

#[test]
fn test_only_a_missing_required_field_is_reported() {
    let required = FieldDefinition::new("title_suffix", FieldKind::Text).required();
    let optional = FieldDefinition::new("note", FieldKind::Text);
    let found = validate(&[required, optional], &values(&[]));
    assert_eq!(found, vec![Problem::new("title_suffix", Reason::Required)]);
}

#[test]
fn test_a_null_value_counts_as_missing_for_a_required_field() {
    let required = FieldDefinition::new("title_suffix", FieldKind::Text).required();
    let found = validate(&[required], &values(&[("title_suffix", Value::Null)]));
    assert_eq!(found.len(), 1);
}
