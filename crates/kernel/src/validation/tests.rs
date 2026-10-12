use serde_json::json;

use super::*;
use crate::field::FieldKind;

fn values_of(json: Value) -> FieldValues {
    json.as_object().unwrap().clone()
}

fn problem(field: &str, reason: Reason) -> Problem {
    Problem::new(field, reason)
}

fn window() -> Vec<FieldDefinition> {
    vec![
        FieldDefinition::new("planned_start", FieldKind::Datetime),
        FieldDefinition::new("planned_end", FieldKind::Datetime).after("planned_start"),
    ]
}

#[test]
fn values_of_every_kind_are_accepted() {
    let definitions = vec![
        FieldDefinition::new("summary", FieldKind::Text),
        FieldDefinition::new("notes", FieldKind::Markdown),
        FieldDefinition::new("impact", FieldKind::Number),
        FieldDefinition::new("urgent", FieldKind::Bool),
        FieldDefinition::new("planned_start", FieldKind::Datetime),
        FieldDefinition::new("risk", FieldKind::Enum).with_values(&["low", "high"]),
        FieldDefinition::new("assignee", FieldKind::UserReference),
        FieldDefinition::new("parent", FieldKind::RecordReference),
        FieldDefinition::new(
            "watchers",
            FieldKind::List(Box::new(FieldKind::UserReference)),
        ),
    ];
    let values = values_of(json!({
        "summary": "Upgrade", "notes": "# Plan", "impact": 2, "urgent": true,
        "planned_start": "2026-11-02T10:00Z", "risk": "low", "assignee": "ada",
        "parent": "CHG-12", "watchers": ["ada", "grace"],
    }));

    assert_eq!(validate(&definitions, &values), vec![]);
}

#[test]
fn a_value_of_the_wrong_kind_names_the_field_and_the_expected_kind() {
    let values = values_of(json!({ "planned_start": "next tuesday" }));

    let problems = validate(&window(), &values);

    assert_eq!(
        problems,
        vec![problem(
            "planned_start",
            Reason::WrongKind {
                expected: FieldKind::Datetime
            }
        )]
    );
    assert_eq!(
        problems[0].to_string(),
        "planned_start: expected kind datetime"
    );
}

#[test]
fn every_declared_check_failing_is_reported_at_once() {
    let definitions = vec![
        FieldDefinition::new("risk", FieldKind::Enum).with_values(&["low", "moderate", "high"]),
        FieldDefinition::new("impact", FieldKind::Number)
            .with_min(1.0)
            .with_max(3.0),
    ];
    let values = values_of(json!({ "risk": "extreme", "impact": 5 }));

    let problems = validate(&definitions, &values);

    let allowed = ["low", "moderate", "high"].map(String::from).to_vec();
    assert_eq!(
        problems,
        vec![
            problem("risk", Reason::NotAllowed { allowed }),
            problem("impact", Reason::AboveMax { max: 3.0 }),
        ]
    );
}

#[test]
fn a_number_below_the_minimum_is_refused() {
    let definitions = vec![FieldDefinition::new("impact", FieldKind::Number).with_min(1.0)];

    let problems = validate(&definitions, &values_of(json!({ "impact": 0 })));

    assert_eq!(
        problems,
        vec![problem("impact", Reason::BelowMin { min: 1.0 })]
    );
}

#[test]
fn a_field_that_must_come_after_another_is_refused_when_it_does_not() {
    let values = values_of(json!({
        "planned_start": "2026-11-02T10:00Z", "planned_end": "2026-11-02T09:00Z",
    }));

    let problems = validate(&window(), &values);

    assert_eq!(
        problems[0].to_string(),
        "planned_end: must be after planned_start"
    );
    assert_eq!(problems.len(), 1);
}

#[test]
fn the_same_moment_is_not_after() {
    let values = values_of(json!({
        "planned_start": "2026-11-02T10:00Z", "planned_end": "2026-11-02T11:00+01:00",
    }));

    assert_eq!(validate(&window(), &values).len(), 1);
}

#[test]
fn a_field_after_another_is_accepted_when_the_other_has_no_value() {
    let values = values_of(json!({ "planned_end": "2026-11-02T09:00Z" }));

    assert_eq!(validate(&window(), &values), vec![]);
}

#[test]
fn only_the_required_field_without_a_value_is_reported() {
    let definitions = vec![
        FieldDefinition::new("title_suffix", FieldKind::Text).required(),
        FieldDefinition::new("nickname", FieldKind::Text),
    ];

    let problems = validate(&definitions, &FieldValues::new());

    assert_eq!(problems, vec![problem("title_suffix", Reason::Required)]);
}

#[test]
fn a_null_counts_as_no_value() {
    let definitions = vec![FieldDefinition::new("title_suffix", FieldKind::Text).required()];

    let problems = validate(&definitions, &values_of(json!({ "title_suffix": null })));

    assert_eq!(problems, vec![problem("title_suffix", Reason::Required)]);
}

#[test]
fn each_bad_item_of_a_list_is_reported() {
    let definitions = vec![
        FieldDefinition::new("scores", FieldKind::List(Box::new(FieldKind::Number))).with_max(10.0),
    ];

    let problems = validate(&definitions, &values_of(json!({ "scores": [1, "x", 11] })));

    assert_eq!(problems.len(), 2);
}

#[test]
fn an_enum_field_without_declared_values_refuses_every_value() {
    let definitions = vec![FieldDefinition::new("risk", FieldKind::Enum)];

    let problems = validate(&definitions, &values_of(json!({ "risk": "low" })));

    assert_eq!(
        problems,
        vec![problem("risk", Reason::NotAllowed { allowed: vec![] })]
    );
}

#[test]
fn a_list_field_given_a_single_value_is_refused() {
    let kind = FieldKind::List(Box::new(FieldKind::Text));
    let definitions = vec![FieldDefinition::new("labels", kind.clone())];

    let problems = validate(&definitions, &values_of(json!({ "labels": "a" })));

    assert_eq!(
        problems,
        vec![problem("labels", Reason::WrongKind { expected: kind })]
    );
}
