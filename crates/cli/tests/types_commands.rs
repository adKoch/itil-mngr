// Over 200 lines (clean-code rule 11): the scenarios share the builders below, and tests/support/ is outside this task.
mod support;

use kernel::{FieldDefinition, FieldKind, Trait};
use serde_json::Value;
use storage::Database;
use support::Sandbox;

const CHANGE_TOML: &str = r#"
key = "change"
name = "Change"
prefix = "CHG"
trait_keys = ["scheduling"]

[[own_fields]]
name = "risk"
kind = "enum"
values = ["low", "high"]

[[own_fields]]
name = "score"
kind = "number"
min = 1
max = 5

[workflow]
states = ["new", "assess", "closed"]
transitions = [
  { from = "new", to = "assess" },
  { from = "assess", to = "closed" },
]

[required_on]
assess = ["risk"]
"#;

/// A database in the sandbox that holds the trait "scheduling".
fn database_with_scheduling_trait(sandbox: &Sandbox) -> String {
    let path = sandbox.path("itil.db");
    let mut database = Database::open(&path).unwrap();
    let start = FieldDefinition::new("planned_start", FieldKind::Datetime).required();
    let scheduling = Trait::new("scheduling", "Scheduling").with_field(start);
    database
        .add_trait(scheduling, "2026-10-11T09:00:00Z")
        .unwrap();
    path.display().to_string()
}

fn write_file(sandbox: &Sandbox, name: &str, text: &str) -> String {
    let path = sandbox.path(name);
    std::fs::write(&path, text).unwrap();
    path.display().to_string()
}

fn stdout_json(output: std::process::Output) -> Value {
    serde_json::from_slice(&output.stdout).expect("stdout is one JSON object")
}

fn add_change(sandbox: &Sandbox, database: &str) {
    let file = write_file(sandbox, "change.toml", CHANGE_TOML);
    let arguments = ["--db", database, "type", "add", file.as_str()];
    sandbox.itil().args(arguments).assert().success();
}

#[test]
fn an_added_type_is_listed_with_its_prefix() {
    let sandbox = Sandbox::new();
    let database = database_with_scheduling_trait(&sandbox);
    add_change(&sandbox, &database);

    let listed = sandbox
        .itil()
        .args(["--db", &database, "type", "list"])
        .assert()
        .success();
    let text = String::from_utf8_lossy(&listed.get_output().stdout).into_owned();
    assert!(text.contains("change (CHG)"), "{text}");

    let json = sandbox
        .itil()
        .args(["--db", &database, "--json", "type", "list"])
        .output()
        .unwrap();
    assert_eq!(stdout_json(json)["types"][0]["prefix"], "CHG");
}

#[test]
fn a_shown_type_names_traits_fields_workflow_and_rules() {
    let sandbox = Sandbox::new();
    let database = database_with_scheduling_trait(&sandbox);
    add_change(&sandbox, &database);

    let shown = sandbox
        .itil()
        .args(["--db", &database, "type", "show", "change"])
        .assert()
        .success();
    let text = String::from_utf8_lossy(&shown.get_output().stdout).into_owned();

    for expected in [
        "scheduling",
        "risk (enum",
        "score (number",
        "new (new), assess (active), closed (done)",
    ] {
        assert!(text.contains(expected), "{expected} missing from:\n{text}");
    }
    assert!(text.contains("assess -> closed") && text.contains("assess: risk"));
}

#[test]
fn a_shown_type_in_json_is_the_type_as_stored() {
    let sandbox = Sandbox::new();
    let database = database_with_scheduling_trait(&sandbox);
    add_change(&sandbox, &database);

    let output = sandbox
        .itil()
        .args(["--db", &database, "--json", "type", "show", "change"])
        .output()
        .unwrap();

    let stored = stdout_json(output);
    assert_eq!(stored["trait_keys"][0], "scheduling");
    assert_eq!(stored["required_on"]["assess"][0], "risk");
}

#[test]
fn a_described_type_is_a_json_schema_with_every_field() {
    let sandbox = Sandbox::new();
    let database = database_with_scheduling_trait(&sandbox);
    add_change(&sandbox, &database);

    let output = sandbox
        .itil()
        .args(["--db", &database, "type", "describe", "change"])
        .output()
        .unwrap();

    let schema = stdout_json(output);
    assert_eq!(
        schema["$schema"],
        "https://json-schema.org/draft/2020-12/schema"
    );
    let properties = &schema["properties"];
    assert_eq!(properties["planned_start"]["format"], "date-time");
    assert_eq!(properties["risk"]["enum"][1], "high");
    assert_eq!(properties["score"]["maximum"], 5.0);
    assert_eq!(schema["required"][0], "planned_start");
    assert_eq!(schema["x-itil"]["workflow"]["states"][2], "closed");
    assert_eq!(schema["x-itil"]["required_on"]["assess"][0], "risk");
}

#[test]
fn a_type_in_a_json_file_is_added_too() {
    let sandbox = Sandbox::new();
    let database = database_with_scheduling_trait(&sandbox);
    let text = r#"{"key":"task","name":"Task","prefix":"TSK",
        "workflow":{"states":["open","done"],"transitions":[{"from":"open","to":"done"}]}}"#;
    let file = write_file(&sandbox, "task.json", text);

    sandbox
        .itil()
        .args(["--db", &database, "type", "add", &file])
        .assert()
        .success();
}

#[test]
fn a_type_using_a_trait_that_is_not_in_the_library_is_refused() {
    let sandbox = Sandbox::new();
    let database = database_with_scheduling_trait(&sandbox);
    let file = write_file(
        &sandbox,
        "bad.toml",
        &CHANGE_TOML.replace("scheduling", "ghost"),
    );

    let refused = sandbox
        .itil()
        .args(["--db", &database, "type", "add", &file])
        .assert()
        .code(1);

    let stderr = String::from_utf8_lossy(&refused.get_output().stderr).into_owned();
    assert!(stderr.contains("ghost"), "{stderr}");
}

#[test]
fn a_type_file_with_an_unknown_key_is_refused_naming_the_key() {
    let sandbox = Sandbox::new();
    let database = database_with_scheduling_trait(&sandbox);
    let file = write_file(
        &sandbox,
        "bad.toml",
        &format!("colour = \"red\"\n{CHANGE_TOML}"),
    );

    let refused = sandbox
        .itil()
        .args(["--db", &database, "type", "add", &file])
        .assert()
        .code(1);

    let stderr = String::from_utf8_lossy(&refused.get_output().stderr).into_owned();
    assert!(stderr.contains("colour"), "{stderr}");
}

#[test]
fn a_type_file_with_a_syntax_error_is_named_on_one_line_with_the_line_number() {
    let sandbox = Sandbox::new();
    let database = database_with_scheduling_trait(&sandbox);
    let file = write_file(&sandbox, "broken.toml", "key = \"change\"\nname = \n");

    let add = ["--db", &database, "type", "add", &file];
    let refused = sandbox.itil().args(add).assert().code(1);

    let stderr = String::from_utf8_lossy(&refused.get_output().stderr).into_owned();
    assert_eq!(stderr.lines().count(), 1, "{stderr}");
    assert!(stderr.starts_with(&format!("error: {file} ")), "{stderr}");
    assert!(stderr.trim_end().ends_with("(line 2)"), "{stderr}");
}

#[test]
fn a_missing_type_file_exits_with_1() {
    let sandbox = Sandbox::new();
    let database = database_with_scheduling_trait(&sandbox);
    let missing = sandbox.path("nothing.toml").display().to_string();

    let add = ["--db", &database, "type", "add", &missing];
    sandbox.itil().args(add).assert().code(1);
}

#[test]
fn showing_an_unknown_type_exits_with_1() {
    let sandbox = Sandbox::new();
    let database = database_with_scheduling_trait(&sandbox);

    let show = ["--db", &database, "type", "show", "nothing"];
    sandbox.itil().args(show).assert().code(1);
}
