//! `itil builtin set assignment on` in a database made by 0.1: the values of the old `assignment` trait become the
//! record's built-in values, and its history shows the move.

#[path = "support/mod.rs"]
mod support;

use std::process::Output;

use kernel::{FieldDefinition, FieldKind, NewRecord, RecordType, Trait, Workflow};
use serde_json::{Value, json};
use storage::{Database, Pack};
use support::Sandbox;

const T0: &str = "2026-10-11T09:00:00Z";

/// The sandbox's database with 0.1's base trait `assignment` on an incident type, and INC-1 assigned to adam in dba.
fn zero_one_sandbox() -> Sandbox {
    let sandbox = Sandbox::new();
    let mut database = Database::open(&sandbox.path("itil.db")).unwrap();
    let old = Trait::new("assignment", "Assignment")
        .with_field(FieldDefinition::new("assignee", FieldKind::UserReference))
        .with_field(FieldDefinition::new("assignment_group", FieldKind::Text));
    let incident = RecordType::new(
        "incident",
        "Incident",
        "INC",
        Workflow::chain(&["new", "closed"]),
    )
    .with_trait("assignment");
    let pack = Pack {
        traits: vec![old],
        types: vec![incident],
    };
    database.load_pack(&pack, T0).unwrap();
    let assigned = NewRecord::new("", 0, "Database down")
        .with_field("assignee", json!("adam"))
        .with_field("assignment_group", json!("dba"));
    database.create_record("incident", assigned, T0).unwrap();
    sandbox
}

fn run(sandbox: &Sandbox, arguments: &[&str]) -> Output {
    let output = sandbox
        .itil()
        .arg("--db")
        .arg(sandbox.path("itil.db"))
        .args(arguments)
        .output()
        .unwrap();
    assert!(output.status.success(), "{arguments:?}: {output:?}");
    output
}

fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn shown_record(sandbox: &Sandbox, key: &str) -> Value {
    let output = run(sandbox, &["--json", "record", "show", key]);
    serde_json::from_slice::<Value>(&output.stdout).unwrap()["record"].clone()
}

/// The changes of a record's history after its creation, without their times.
fn changes_of(sandbox: &Sandbox, key: &str) -> Vec<String> {
    let history = stdout(&run(sandbox, &["record", "history", key]));
    let change = |line: &str| Some(line.split_once("  ")?.1.to_owned());
    history.lines().skip(1).filter_map(change).collect()
}

#[test]
fn turning_assignment_on_moves_the_old_values_and_the_history_shows_it() {
    let sandbox = zero_one_sandbox();

    let set = run(&sandbox, &["builtin", "set", "assignment", "on"]);

    assert_eq!(stdout(&set), "assignment is now on\n");
    let shown = shown_record(&sandbox, "INC-1");
    assert_eq!(
        shown["builtin"],
        json!({"assignee": "adam", "assignment_group": "dba"})
    );
    assert_eq!(shown["fields"], json!({}));
    assert_eq!(
        changes_of(&sandbox, "INC-1"),
        [
            r#"assignee: (none) -> "adam""#,
            r#"assignment_group: (none) -> "dba""#,
            r#"assignee: "adam" -> (none), the trait assignment was removed"#,
            r#"assignment_group: "dba" -> (none), the trait assignment was removed"#,
        ]
    );
    let traits = stdout(&run(&sandbox, &["trait", "list"]));
    assert!(!traits.contains("assignment"), "{traits}");
}
