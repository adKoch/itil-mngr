//! The values of the built-in traits on records: what the modes and known names let a record hold.

use crate::builtin::{
    BuiltinEdit, BuiltinMode, BuiltinModes, BuiltinRules, BuiltinTrait, BuiltinValue, KnownNames,
};
use crate::traits::TraitLibrary;
use crate::types::{RecordType, Workflow};

use super::*;

fn rules(scope: BuiltinMode, assignment: BuiltinMode) -> BuiltinRules {
    let names = |names: &[&str]| names.iter().map(|name| (*name).to_owned()).collect();
    BuiltinRules {
        modes: BuiltinModes {
            scope,
            assignment,
            due: BuiltinMode::On,
        },
        known: KnownNames {
            scopes: names(&["network"]),
            users: names(&["adam"]),
            groups: names(&["dba"]),
        },
    }
}

fn schema_with(rules: BuiltinRules) -> Schema {
    Schema::new(&change_type(), &library())
        .unwrap()
        .with_builtin_rules(rules)
}

fn set(value: BuiltinValue, text: &str) -> RecordEdit {
    BuiltinEdit::set(value, text).into()
}

fn refusal(schema: &Schema, edits: Vec<RecordEdit>) -> Vec<Problem> {
    let record = change_in_state("new");
    match schema.change_record(&record, edits, T1) {
        Err(RecordError::Invalid { problems }) => problems,
        other => panic!("expected a refusal, got {other:?}"),
    }
}

#[test]
fn a_value_of_a_builtin_that_is_off_is_refused_naming_it() {
    let schema = schema_with(rules(BuiltinMode::Off, BuiltinMode::On));

    let problems = refusal(&schema, vec![set(BuiltinValue::Scope, "network")]);

    let reason = Reason::BuiltinOff {
        builtin: BuiltinTrait::Scope,
    };
    assert_eq!(problems, [Problem::new("scope", reason)]);
    assert!(problems[0].to_string().starts_with("scope: "));
}

#[test]
fn an_assignee_and_group_with_assignment_on_each_give_an_event() {
    let schema = schema_with(rules(BuiltinMode::Off, BuiltinMode::On));
    let mut record = change_in_state("new");
    let edits = vec![
        set(BuiltinValue::Assignee, "anyone"),
        set(BuiltinValue::Group, "any group"),
    ];

    let events = schema.change_record(&record, edits, T1).unwrap();
    events.iter().for_each(|event| record.apply(event));

    assert_eq!(events.len(), 2);
    let expected = RecordEvent::BuiltinChanged {
        id: "id-1".into(),
        value: BuiltinValue::Assignee,
        from: None,
        to: Some("anyone".into()),
        at: T1.into(),
    };
    assert_eq!(events[0], expected);
    assert_eq!(
        record.builtin.assignment_group.as_deref(),
        Some("any group")
    );
}

#[test]
fn with_assignment_enforced_an_unknown_assignee_or_group_is_refused_naming_it() {
    let schema = schema_with(rules(BuiltinMode::Off, BuiltinMode::Enforced));
    let edits = vec![
        set(BuiltinValue::Assignee, "adma"),
        set(BuiltinValue::Group, "dbx"),
    ];

    let problems = refusal(&schema, edits);

    let described: Vec<String> = problems.iter().map(Problem::to_string).collect();
    assert_eq!(
        described,
        [
            "assignee: \"adma\" is not a known user",
            "assignment_group: \"dbx\" is not a known group"
        ]
    );
}

#[test]
fn with_assignment_enforced_known_names_are_accepted() {
    let schema = schema_with(rules(BuiltinMode::Off, BuiltinMode::Enforced));
    let edits = vec![
        set(BuiltinValue::Assignee, "adam"),
        set(BuiltinValue::Group, "dba"),
    ];

    let events = schema.change_record(&change_in_state("new"), edits, T1);

    assert_eq!(events.map(|events| events.len()), Ok(2));
}

#[test]
fn with_scope_on_a_scope_must_be_a_known_one_also_on_create() {
    let schema = schema_with(rules(BuiltinMode::On, BuiltinMode::Off));
    let new = new_change().with_builtin(BuiltinValue::Scope, "netwrok");

    let refusal = schema.create(new, T0).unwrap_err();
    let known = new_change().with_builtin(BuiltinValue::Scope, "network");

    assert!(
        refusal
            .to_string()
            .contains("\"netwrok\" is not a known scope")
    );
    let created = schema.create(known, T0).unwrap();
    assert_eq!(created.builtin.scope.as_deref(), Some("network"));
}

#[test]
fn a_due_must_be_a_time_and_no_value_may_be_blank() {
    let schema = schema_with(rules(BuiltinMode::Off, BuiltinMode::On));
    let edits = vec![
        set(BuiltinValue::Due, "next week"),
        set(BuiltinValue::Assignee, " "),
    ];

    let problems = refusal(&schema, edits);

    let due = Reason::WrongKind {
        expected: crate::FieldKind::Datetime,
    };
    let expected = [
        Problem::new("due", due),
        Problem::new("assignee", Reason::Required),
    ];
    assert_eq!(problems, expected);
}

#[test]
fn a_value_held_can_be_cleared_after_its_builtin_is_turned_off() {
    let schema = schema_with(BuiltinRules::default());
    let mut record = change_in_state("new");
    record.builtin.assignee = Some("adam".into());
    let edits = vec![
        BuiltinEdit::clear(BuiltinValue::Assignee).into(),
        RecordEdit::Title("Still changeable".into()),
    ];

    let events = schema.change_record(&record, edits, T1).unwrap();

    assert_eq!(events.len(), 2);
}

#[test]
fn any_type_holds_the_values_apart_from_its_fields() {
    let note = RecordType::new("note", "Note", "NTE", Workflow::chain(&["open", "closed"]));
    let schema = Schema::new(&note, &TraitLibrary::new())
        .unwrap()
        .with_builtin_rules(rules(BuiltinMode::On, BuiltinMode::On));
    let new = NewRecord::new("id-2", 1, "A note")
        .with_builtin(BuiltinValue::Scope, "network")
        .with_builtin(BuiltinValue::Due, "2026-11-01T12:00:00Z");

    let mut record = schema.create(new, T0).unwrap();
    record.apply(&schema.move_to(&record, "closed", T1).unwrap());

    assert!(record.fields.is_empty());
    assert_eq!(record.builtin.scope.as_deref(), Some("network"));
    assert_eq!(record.builtin.due.as_deref(), Some("2026-11-01T12:00:00Z"));
}
