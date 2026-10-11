mod support;

use predicates::prelude::predicate;
use serde_json::Value;
use support::Sandbox;

fn sandbox_with_a_broken_database() -> (Sandbox, std::path::PathBuf) {
    let sandbox = Sandbox::new();
    let path = sandbox.path("broken.db");
    std::fs::write(&path, "this is not a database file at all").expect("the file is written");
    (sandbox, path)
}

#[test]
fn a_refused_database_writes_the_reason_to_stderr_and_exits_with_1() {
    let (sandbox, path) = sandbox_with_a_broken_database();

    sandbox
        .itil()
        .arg("--db")
        .arg(&path)
        .args(["db", "info"])
        .assert()
        .code(1)
        .stdout("")
        .stderr(predicate::str::starts_with("error: "));
}

#[test]
fn with_json_the_refusal_is_one_object_with_the_error_and_its_problems() {
    let (sandbox, path) = sandbox_with_a_broken_database();

    let output = sandbox
        .itil()
        .args(["--json", "--db"])
        .arg(&path)
        .args(["db", "info"])
        .assert()
        .code(1)
        .stdout("")
        .get_output()
        .stderr
        .clone();

    let value: Value = serde_json::from_slice(&output).expect("stderr is one JSON object");
    assert!(value["error"].is_string());
    assert!(
        value["problems"]
            .as_array()
            .is_some_and(|list| !list.is_empty())
    );
}

#[test]
fn an_unknown_command_exits_with_2_and_shows_the_usage() {
    Sandbox::new()
        .itil()
        .arg("frobnicate")
        .assert()
        .code(2)
        .stderr(predicate::str::contains("Usage:"));
}

#[test]
fn an_unknown_option_exits_with_2_and_shows_the_usage() {
    Sandbox::new()
        .itil()
        .args(["db", "info", "--frobnicate"])
        .assert()
        .code(2)
        .stderr(predicate::str::contains("Usage:"));
}
