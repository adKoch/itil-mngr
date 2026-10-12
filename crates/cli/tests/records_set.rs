//! `record set`: several changes checked together, all or nothing.

mod records_support;

use predicates::prelude::predicate;
use records_support::Itil;
use serde_json::Value;

fn history_length(itil: &Itil) -> usize {
    let history = itil.succeeds_with_json(&["record", "history", "CHG-1"]);
    history.as_array().expect("the history is an array").len()
}

/// Runs a set with `--json` that must be refused and returns the JSON error it prints.
fn refusal(itil: &Itil, arguments: &[&str]) -> Value {
    let mut all = vec!["--json", "record", "set"];
    all.extend_from_slice(arguments);
    let output = itil.command(&all).assert().code(1).get_output().clone();
    serde_json::from_slice(&output.stderr).expect("stderr is one JSON value")
}

/// The problems a refused set lists.
fn refused_problems(itil: &Itil, arguments: &[&str]) -> Vec<String> {
    let error = refusal(itil, arguments);
    serde_json::from_value(error["problems"].clone()).expect("the problems are text")
}

#[test]
fn a_valid_change_is_saved_and_a_field_can_be_cleared() {
    let itil = Itil::with_change_and_task_types().with_planned_change();

    itil.command(&[
        "record",
        "set",
        "CHG-1",
        "--set",
        "planned_end=2026-11-03T09:00Z",
    ])
    .assert()
    .success()
    .stdout("CHG-1 updated\n");
    itil.command(&["record", "set", "CHG-1", "--clear", "planned_end"])
        .assert()
        .success();

    let shown = itil.succeeds_with_json(&["record", "show", "CHG-1"]);
    assert!(shown["record"]["fields"].get("planned_end").is_none());
}

#[test]
fn changes_valid_only_together_are_saved_together() {
    let itil = Itil::with_change_and_task_types().with_planned_change();

    itil.command(&[
        "record",
        "set",
        "CHG-1",
        "--set",
        "planned_end=2026-10-31T09:00Z",
        "--set",
        "planned_start=2026-10-30T09:00Z",
    ])
    .assert()
    .success()
    .stdout("CHG-1 updated\n");

    let shown = itil.succeeds_with_json(&["record", "show", "CHG-1"]);
    assert_eq!(
        shown["record"]["fields"]["planned_start"],
        "2026-10-30T09:00Z"
    );
    assert_eq!(
        shown["record"]["fields"]["planned_end"],
        "2026-10-31T09:00Z"
    );
}

#[test]
fn a_refused_set_lists_every_problem_and_changes_nothing() {
    let itil = Itil::with_change_and_task_types().with_planned_change();
    let events_before = history_length(&itil);

    let problems = refused_problems(
        &itil,
        &[
            "CHG-1",
            "--set",
            "backout_plan=restore",
            "--set",
            "not an assignment",
            "--set",
            "planned_end=2026-10-30T09:00Z",
            "--set",
            "colour=red",
        ],
    );

    assert_eq!(problems.len(), 3, "{problems:?}");
    let named = ["not an assignment", "planned_end", "colour"];
    for (problem, name) in problems.iter().zip(named) {
        assert!(problem.contains(name), "{problems:?}");
    }
    let shown = itil.succeeds_with_json(&["record", "show", "CHG-1"]);
    assert!(shown["record"]["fields"].get("backout_plan").is_none());
    assert_eq!(history_length(&itil), events_before);
}

#[test]
fn clearing_a_field_the_record_cannot_have_is_refused_naming_it() {
    let itil = Itil::with_change_and_task_types().with_planned_change();

    itil.command(&["record", "set", "CHG-1", "--clear", "colour"])
        .assert()
        .code(1)
        .stderr(predicate::str::contains("colour"));
}

#[test]
fn a_set_that_changes_nothing_says_so_and_logs_nothing() {
    let itil = Itil::with_change_and_task_types().with_planned_change();
    let events_before = history_length(&itil);

    itil.command(&[
        "record",
        "set",
        "CHG-1",
        "--set",
        "planned_end=2026-11-02T09:00Z",
        "--clear",
        "backout_plan",
    ])
    .assert()
    .success()
    .stdout("CHG-1 unchanged\n");

    assert_eq!(history_length(&itil), events_before);
}

#[test]
fn setting_nothing_or_too_much_is_refused() {
    let itil = Itil::with_change_and_task_types().with_planned_change();
    let too_many: Vec<String> = (0..101)
        .map(|n| format!("--set=backout_plan=v{n}"))
        .collect();
    let mut arguments = vec!["record", "set", "CHG-1"];
    arguments.extend(too_many.iter().map(String::as_str));

    itil.command(&["record", "set", "CHG-1"])
        .assert()
        .code(1)
        .stderr(predicate::str::contains("at least one"));
    itil.command(&arguments)
        .assert()
        .code(1)
        .stderr(predicate::str::contains("at most 100"));
}

#[test]
fn a_field_both_set_and_cleared_is_refused_naming_it() {
    let itil = Itil::with_change_and_task_types().with_planned_change();
    let events_before = history_length(&itil);

    let problems = refused_problems(
        &itil,
        &[
            "CHG-1",
            "--clear",
            "backout_plan",
            "--set",
            "backout_plan=x",
        ],
    );

    assert_eq!(problems.len(), 1, "{problems:?}");
    assert!(problems[0].contains("backout_plan"), "{problems:?}");
    let shown = itil.succeeds_with_json(&["record", "show", "CHG-1"]);
    assert!(shown["record"]["fields"].get("backout_plan").is_none());
    assert_eq!(history_length(&itil), events_before);
}

#[test]
fn an_unreadable_value_and_a_refused_value_have_the_same_heading() {
    let itil = Itil::with_change_and_task_types().with_planned_change();
    let too_early = "planned_end=2026-10-30T09:00Z";

    let unreadable = refusal(
        &itil,
        &["CHG-1", "--set", "not an assignment", "--set", too_early],
    );
    let refused = refusal(&itil, &["CHG-1", "--set", too_early]);

    assert_eq!(unreadable["error"], refused["error"]);
    assert_eq!(unreadable["problems"].as_array().unwrap().len(), 2);
    assert_eq!(refused["problems"].as_array().unwrap().len(), 1);
}
