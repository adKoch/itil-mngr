//! `itil user`: users are added, listed and shown, kept after reopening, and a key in use is refused.

mod support;

use serde_json::{Value, json};
use support::Sandbox;

fn itil_on_database(sandbox: &Sandbox, arguments: &[&str]) -> assert_cmd::assert::Assert {
    let database = sandbox.path("itil.db").display().to_string();
    sandbox
        .itil()
        .args(["--db", &database])
        .args(arguments)
        .assert()
}

fn stdout_of(assert: assert_cmd::assert::Assert) -> String {
    String::from_utf8_lossy(&assert.success().get_output().stdout).into_owned()
}

fn add_adam(sandbox: &Sandbox) {
    itil_on_database(sandbox, &["user", "add", "adam", "--name", "Adam K"]).success();
}

#[test]
fn an_added_user_is_listed_with_the_display_name() {
    let sandbox = Sandbox::new();
    add_adam(&sandbox);
    itil_on_database(&sandbox, &["user", "add", "eve"]).success();

    let listed = stdout_of(itil_on_database(&sandbox, &["user", "list"]));

    assert_eq!(listed, "adam (Adam K)\neve\n");
}

#[test]
fn the_user_list_in_json_holds_each_user_as_stored() {
    let sandbox = Sandbox::new();
    add_adam(&sandbox);

    let output = stdout_of(itil_on_database(&sandbox, &["--json", "user", "list"]));
    let listed: Value = serde_json::from_str(&output).unwrap();

    assert_eq!(
        listed,
        json!({ "users": [{ "key": "adam", "name": "Adam K" }] })
    );
}

#[test]
fn adding_a_user_shows_it_with_no_groups() {
    let sandbox = Sandbox::new();

    let shown = stdout_of(itil_on_database(
        &sandbox,
        &["user", "add", "adam", "--name", "Adam K"],
    ));

    assert_eq!(shown, "adam (Adam K)\ngroups: none\n");
}

#[test]
fn a_user_key_in_use_is_refused_naming_it() {
    let sandbox = Sandbox::new();
    add_adam(&sandbox);

    itil_on_database(&sandbox, &["user", "add", "adam"])
        .code(1)
        .stderr("error: user \"adam\" already exists\n");
}

#[test]
fn showing_an_unknown_user_is_refused_naming_it() {
    let sandbox = Sandbox::new();

    itil_on_database(&sandbox, &["user", "show", "adma"])
        .code(1)
        .stderr("error: there is no user \"adma\"\n");
}
