//! TSK-033: the built-in values on records: `--scope`, `--assignee`, `--group` and `--due` on create and set, the
//! `--set` names that stand for them, and the refusal of a value whose built-in trait is off.

mod builtin_support;

use builtin_support::{Itil, text};
use serde_json::{Value, json};

/// A pack database with an incident assigned to adam in dba, due on 2026-11-01.
fn with_assigned_incident() -> Itil {
    let itil = Itil::initialized(&[]);
    itil.succeeds(&[
        "record",
        "create",
        "incident",
        "--title",
        "X",
        "--assignee",
        "adam",
        "--group",
        "dba",
        "--due",
        "2026-11-01T12:00Z",
    ]);
    itil
}

fn builtin_of(itil: &Itil, record: &str) -> Value {
    itil.json(&["record", "show", record])["record"]["builtin"].clone()
}

fn history_lines(itil: &Itil) -> Vec<String> {
    let history = itil.succeeds(&["record", "history", "INC-1"]);
    history.lines().skip(1).map(str::to_owned).collect()
}

#[test]
fn created_values_are_shown_in_text_and_json() {
    let itil = with_assigned_incident();

    let shown = itil.succeeds(&["record", "show", "INC-1"]);

    let lines = "assignee: adam\nassignment_group: dba\ndue: 2026-11-01T12:00Z\n";
    assert!(shown.ends_with(lines), "{shown}");
    assert_eq!(
        builtin_of(&itil, "INC-1"),
        json!({ "assignee": "adam", "assignment_group": "dba", "due": "2026-11-01T12:00Z" })
    );
}

#[test]
fn set_changes_each_value_and_logs_every_change() {
    let itil = with_assigned_incident();
    itil.succeeds(&["builtin", "set", "scope", "on"]);

    let arguments = [
        "--assignee",
        "bob",
        "--group",
        "ops",
        "--due",
        "2026-12-01T00:00Z",
    ];
    itil.succeeds(&[&["record", "set", "INC-1"], &arguments[..]].concat());
    let scoped = itil.run(&["record", "set", "INC-1", "--scope", "payments"]);

    assert_eq!(builtin_of(&itil, "INC-1")["assignee"], "bob");
    assert_eq!(builtin_of(&itil, "INC-1")["due"], "2026-12-01T00:00Z");
    let changes: Vec<String> = history_lines(&itil)
        .iter()
        .map(|line| {
            line.split_once("  ")
                .expect("time, then the change")
                .1
                .to_owned()
        })
        .collect();
    assert_eq!(
        changes,
        [
            "assignee: \"adam\" -> \"bob\"",
            "assignment_group: \"dba\" -> \"ops\"",
            "due: \"2026-11-01T12:00Z\" -> \"2026-12-01T00:00Z\""
        ]
    );
    assert_eq!(scoped.status.code(), Some(1), "no scope is known yet");
    assert!(text(&scoped.stderr).contains("\"payments\" is not a known scope"));
}

#[test]
fn a_scope_while_scope_is_off_is_refused_naming_it_and_nothing_is_saved() {
    let itil = with_assigned_incident();

    let refused = itil.run(&[
        "record",
        "set",
        "INC-1",
        "--scope",
        "x",
        "--assignee",
        "eve",
    ]);
    let created = itil.run(&["record", "create", "task", "--title", "T", "--scope", "x"]);

    for output in [&refused, &created] {
        assert_eq!(output.status.code(), Some(1));
        assert_eq!(
            text(&output.stderr),
            "error: scope: cannot be set while the built-in trait scope is off\n"
        );
    }
    assert_eq!(builtin_of(&itil, "INC-1")["assignee"], "adam");
}

#[test]
fn set_and_clear_with_a_built_in_value_name_change_the_built_in_value() {
    let itil = Itil::initialized(&[]);
    let assigned = ["--set", "assignee=carol", "--set", "assignment_group=ops"];
    itil.succeeds(&[&["record", "create", "task", "--title", "T"], &assigned[..]].concat());

    itil.succeeds(&[
        "record",
        "set",
        "TSK-1",
        "--set",
        "due=2026-11-01T12:00Z",
        "--clear",
        "assignee",
    ]);

    let record = &itil.json(&["record", "show", "TSK-1"])["record"];
    assert_eq!(
        record["builtin"],
        json!({ "assignment_group": "ops", "due": "2026-11-01T12:00Z" })
    );
    assert_eq!(record["fields"], json!({}));
}

#[test]
fn an_unreadable_value_is_listed_with_a_value_whose_trait_is_off() {
    let itil = with_assigned_incident();

    let refused = itil.run(&[
        "record",
        "set",
        "INC-1",
        "--set",
        "impact=high",
        "--scope",
        "x",
    ]);

    assert_eq!(refused.status.code(), Some(1));
    assert_eq!(
        text(&refused.stderr),
        "error: impact: \"high\" is not a number\n\
         error: scope: cannot be set while the built-in trait scope is off\n"
    );
}

#[test]
fn a_value_given_to_its_option_and_to_clear_is_refused_naming_it() {
    let itil = with_assigned_incident();

    let refused = itil.run(&[
        "record",
        "set",
        "INC-1",
        "--group",
        "ops",
        "--clear",
        "assignment_group",
    ]);

    assert_eq!(refused.status.code(), Some(1));
    assert!(
        text(&refused.stderr)
            .contains("assignment_group: give either its option or --clear, not both")
    );
}
