//! Who runs the command: `ITIL_USER`, then `itil db set me`, shown by `itil db info` (REQ-002 §2.5).

mod support;

use std::path::PathBuf;

use assert_cmd::Command;
use predicates::prelude::predicate;
use serde_json::{Value, json};
use support::Sandbox;

/// `itil --db <the sandbox database>` without `ITIL_USER`; a test sets it on this child process only.
fn itil(sandbox: &Sandbox) -> Command {
    let mut command = sandbox.itil();
    command
        .env_remove("ITIL_USER")
        .arg("--db")
        .arg(database(sandbox));
    command
}

fn database(sandbox: &Sandbox) -> PathBuf {
    sandbox.path("itil.db")
}

fn info_json(command: &mut Command) -> Value {
    let output = command.args(["--json", "db", "info"]).assert().success();
    serde_json::from_slice(&output.get_output().stdout).expect("stdout is one JSON object")
}

#[test]
fn itil_user_names_me_in_db_info() {
    let sandbox = Sandbox::new();

    itil(&sandbox)
        .env("ITIL_USER", "adam")
        .args(["db", "info"])
        .assert()
        .success()
        .stdout(predicate::str::contains("me: adam (from ITIL_USER)\n"));
}

#[test]
fn itil_user_names_me_in_the_json_of_db_info() {
    let sandbox = Sandbox::new();

    let info = info_json(itil(&sandbox).env("ITIL_USER", "adam"));

    let expected = json!({
        "path": database(&sandbox).display().to_string(),
        "schema_version": 5,
        "me": "adam",
    });
    assert_eq!(info, expected);
}

#[test]
fn db_set_me_names_me_for_later_commands() {
    let sandbox = Sandbox::new();

    itil(&sandbox)
        .args(["db", "set", "me", "adam"])
        .assert()
        .success()
        .stdout("me is now adam\n");

    itil(&sandbox)
        .args(["db", "info"])
        .assert()
        .success()
        .stdout(predicate::str::contains("me: adam (from the database)\n"));
    assert_eq!(info_json(&mut itil(&sandbox))["me"], "adam");
}

#[test]
fn itil_user_wins_over_the_database() {
    let sandbox = Sandbox::new();
    itil(&sandbox)
        .env("ITIL_USER", "eve")
        .args(["db", "set", "me", "adam"])
        .assert()
        .success()
        .stdout("me is now adam\nITIL_USER (eve) wins while it is set\n");

    let info = info_json(itil(&sandbox).env("ITIL_USER", "eve"));

    assert_eq!(info["me"], "eve");
}

#[test]
fn without_either_db_info_says_me_is_not_set_and_how_to_set_it() {
    let sandbox = Sandbox::new();

    itil(&sandbox)
        .env("ITIL_USER", "")
        .args(["db", "info"])
        .assert()
        .success()
        .stdout(predicate::str::contains(
            "me: not set; set ITIL_USER or run `itil db set me <user>`\n",
        ));
    assert_eq!(info_json(&mut itil(&sandbox)).get("me"), None);
}

#[test]
fn a_blank_me_is_refused_and_nothing_is_stored() {
    let sandbox = Sandbox::new();

    itil(&sandbox)
        .args(["db", "set", "me", " "])
        .assert()
        .code(1)
        .stderr("error: me cannot be blank\n");

    assert_eq!(info_json(&mut itil(&sandbox)).get("me"), None);
}

#[test]
fn an_unknown_setting_is_a_usage_error_naming_the_known_ones() {
    let sandbox = Sandbox::new();

    itil(&sandbox)
        .args(["db", "set", "colour", "red"])
        .assert()
        .code(2)
        .stderr(predicate::str::contains("expected one of me"));
}

#[test]
fn json_of_db_set_names_the_setting_and_its_value() {
    let sandbox = Sandbox::new();

    let output = itil(&sandbox)
        .args(["--json", "db", "set", "me", "adam"])
        .assert()
        .success();

    let value: Value = serde_json::from_slice(&output.get_output().stdout).unwrap();
    assert_eq!(value, json!({ "setting": "me", "value": "adam" }));
}
