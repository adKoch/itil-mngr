//! TSK-033: the built-in values on records: `--scope`, `--assignee`, `--group` and `--due` on create and set, and
//! the `--set` and `--clear` names that stand for them.

mod builtin_support;

use builtin_support::Itil;
use serde_json::json;

#[test]
fn created_values_are_shown_in_text_and_json() {
    let itil = Itil::with_assigned_incident();

    let shown = itil.succeeds(&["record", "show", "INC-1"]);

    let lines = "assignee: adam\nassignment_group: dba\ndue: 2026-11-01T12:00Z\n";
    assert!(shown.ends_with(lines), "{shown}");
    assert_eq!(
        itil.builtin_of("INC-1"),
        json!({ "assignee": "adam", "assignment_group": "dba", "due": "2026-11-01T12:00Z" })
    );
}

#[test]
fn set_changes_the_assignee_group_and_due_and_logs_each_change() {
    let itil = Itil::with_assigned_incident();

    let arguments = [
        "--assignee",
        "bob",
        "--group",
        "ops",
        "--due",
        "2026-12-01T00:00Z",
    ];
    itil.succeeds(&[&["record", "set", "INC-1"], &arguments[..]].concat());

    assert_eq!(
        itil.builtin_of("INC-1"),
        json!({ "assignee": "bob", "assignment_group": "ops", "due": "2026-12-01T00:00Z" })
    );
    assert_eq!(
        itil.changes_of("INC-1"),
        [
            "assignee: \"adam\" -> \"bob\"",
            "assignment_group: \"dba\" -> \"ops\"",
            "due: \"2026-11-01T12:00Z\" -> \"2026-12-01T00:00Z\""
        ]
    );
}

#[test]
fn set_changes_the_scope_to_another_known_scope_and_logs_it() {
    let itil = Itil::initialized(&[]);
    itil.succeeds(&["builtin", "set", "scope", "on"]);
    itil.succeeds(&["scope", "add", "payments", "--name", "Payments"]);
    itil.succeeds(&["scope", "add", "ops", "--name", "Ops"]);
    itil.succeeds(&[
        "record", "create", "incident", "--title", "X", "--scope", "payments",
    ]);

    let updated = itil.succeeds(&["record", "set", "INC-1", "--scope", "ops"]);

    assert_eq!(updated, "INC-1 updated\n");
    assert_eq!(itil.builtin_of("INC-1"), json!({ "scope": "ops" }));
    assert_eq!(itil.changes_of("INC-1"), ["scope: \"payments\" -> \"ops\""]);
}

#[test]
fn set_and_clear_with_a_built_in_value_name_change_the_built_in_value() {
    let itil = Itil::initialized(&[]);
    let assigned = ["--set", "assignee=carol", "--set", "assignment_group=ops"];
    itil.succeeds(&[&["record", "create", "task", "--title", "T"], &assigned[..]].concat());

    let changes = ["--set", "due=2026-11-01T12:00Z", "--clear", "assignee"];
    itil.succeeds(&[&["record", "set", "TSK-1"], &changes[..]].concat());

    let record = &itil.json(&["record", "show", "TSK-1"])["record"];
    assert_eq!(
        record["builtin"],
        json!({ "assignment_group": "ops", "due": "2026-11-01T12:00Z" })
    );
    assert_eq!(record["fields"], json!({}));
}
