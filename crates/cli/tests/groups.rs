//! `itil group`: groups and their members are added and shown, kept after reopening, and a key in use or an
//! unknown member is refused.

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

fn adam_in_dba(sandbox: &Sandbox) {
    itil_on_database(sandbox, &["user", "add", "adam", "--name", "Adam K"]).success();
    itil_on_database(sandbox, &["group", "add", "dba"]).success();
    itil_on_database(sandbox, &["group", "add-member", "dba", "adam"]).success();
}

#[test]
fn a_group_shows_its_members_with_their_display_names() {
    let sandbox = Sandbox::new();
    adam_in_dba(&sandbox);

    let shown = stdout_of(itil_on_database(&sandbox, &["group", "show", "dba"]));

    assert_eq!(shown, "dba, 1 member\n  adam (Adam K)\n");
}

#[test]
fn a_group_in_json_is_the_group_as_stored() {
    let sandbox = Sandbox::new();
    adam_in_dba(&sandbox);

    let output = stdout_of(itil_on_database(
        &sandbox,
        &["--json", "group", "show", "dba"],
    ));
    let shown: Value = serde_json::from_str(&output).unwrap();

    assert_eq!(
        shown,
        json!({ "key": "dba", "name": null, "members": ["adam"] })
    );
}

#[test]
fn the_group_list_and_the_users_groups_name_the_membership() {
    let sandbox = Sandbox::new();
    adam_in_dba(&sandbox);
    itil_on_database(&sandbox, &["group", "add", "ops", "--name", "Operations"]).success();

    let groups = stdout_of(itil_on_database(&sandbox, &["group", "list"]));
    let user = stdout_of(itil_on_database(&sandbox, &["user", "show", "adam"]));

    assert_eq!(groups, "dba, 1 member\nops (Operations), 0 members\n");
    assert_eq!(user, "adam (Adam K)\ngroups: dba\n");
}

#[test]
fn a_group_key_in_use_is_refused_naming_it() {
    let sandbox = Sandbox::new();
    adam_in_dba(&sandbox);

    itil_on_database(&sandbox, &["group", "add", "dba"])
        .code(1)
        .stderr("error: group \"dba\" already exists\n");
}

#[test]
fn an_unknown_user_or_group_is_refused_as_a_member_naming_it() {
    let sandbox = Sandbox::new();
    adam_in_dba(&sandbox);

    itil_on_database(&sandbox, &["group", "add-member", "dba", "adma"])
        .code(1)
        .stderr("error: there is no user \"adma\"\n");
    itil_on_database(&sandbox, &["--json", "group", "add-member", "dbx", "adam"])
        .code(1)
        .stderr("{\"error\":\"there is no group \\\"dbx\\\"\",\"problems\":[\"there is no group \\\"dbx\\\"\"]}\n");
}
