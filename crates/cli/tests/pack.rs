//! TSK-024: a database file the binary creates starts with the ITIL pack.

mod support;

use std::path::Path;
use std::process::Output;

use serde_json::Value;
use support::Sandbox;

const BASE_TRAITS: [&str; 5] = [
    "prioritization",
    "categorization",
    "service_context",
    "planned_window",
    "resolution",
];

const DEFAULT_VIEWS: [&str; 9] = [
    "mine",
    "group_queue",
    "urgent",
    "in_flight",
    "coming_up",
    "stale",
    "overdue",
    "recent",
    "known_errors",
];

/// A sandbox and a database path the binary has not created yet.
struct Fresh {
    sandbox: Sandbox,
    database: String,
}

impl Fresh {
    fn new() -> Self {
        let sandbox = Sandbox::new();
        let database = sandbox.path("fresh.db").display().to_string();
        Self { sandbox, database }
    }

    fn run(&self, arguments: &[&str]) -> Output {
        self.sandbox
            .itil()
            .args(["--db", &self.database])
            .args(arguments)
            .output()
            .expect("the binary runs")
    }

    fn json(&self, arguments: &[&str]) -> Value {
        let output = self.run(&[&["--json"], arguments].concat());
        assert!(output.status.success(), "{arguments:?}: {output:?}");
        serde_json::from_slice(&output.stdout).expect("stdout is one JSON object")
    }

    fn refusal(&self, arguments: &[&str]) -> String {
        let output = self.run(arguments);
        assert_eq!(output.status.code(), Some(1), "{arguments:?}: {output:?}");
        String::from_utf8_lossy(&output.stderr).into_owned()
    }

    fn state_after_move(&self, key: &str, state: &str) -> Value {
        self.json(&["record", "move", key, state]);
        self.json(&["record", "show", key])["record"]["state"].clone()
    }
}

fn listed(list: &Value, field: &str) -> Vec<(String, String)> {
    let items = list.as_array().expect("a list");
    items
        .iter()
        .map(|item| {
            (
                item["key"].as_str().unwrap().to_owned(),
                item[field].to_string(),
            )
        })
        .collect()
}

#[test]
fn the_first_command_on_a_new_file_finds_the_six_types_with_their_prefixes() {
    let fresh = Fresh::new();

    let types = listed(&fresh.json(&["type", "list"])["types"], "prefix");

    let expected = [
        ("incident", "INC"),
        ("problem", "PRB"),
        ("change", "CHG"),
        ("service_request", "REQ"),
        ("release", "REL"),
        ("task", "TSK"),
    ];
    for (key, prefix) in expected {
        let wanted = (key.to_owned(), format!("\"{prefix}\""));
        assert!(types.contains(&wanted), "{key} ({prefix}) in {types:?}");
    }
    assert_eq!(types.len(), 6, "{types:?}");
}

#[test]
fn a_new_file_has_the_five_base_traits() {
    let fresh = Fresh::new();

    let traits = listed(&fresh.json(&["trait", "list"])["traits"], "origin");

    let expected: Vec<(String, String)> = BASE_TRAITS
        .iter()
        .map(|key| ((*key).to_owned(), "\"base\"".to_owned()))
        .collect();
    assert_eq!(traits, expected);
}

#[test]
fn editing_or_removing_a_base_trait_is_refused_naming_it() {
    let fresh = Fresh::new();
    let edited = fresh.sandbox.path("categorization.toml");
    std::fs::write(&edited, "key = \"categorization\"\nname = \"Renamed\"\n").expect("written");

    let edit = fresh.refusal(&["trait", "edit", edited.to_str().unwrap()]);
    let removal = fresh.refusal(&["trait", "remove", "categorization", "--yes"]);
    let plan = fresh.refusal(&["trait", "remove", "prioritization"]);

    for stderr in [edit, removal] {
        assert!(
            stderr.contains("\"categorization\" is a base trait"),
            "{stderr}"
        );
    }
    assert!(
        plan.contains("\"prioritization\" is a base trait"),
        "{plan}"
    );
}

#[test]
fn an_incident_moves_new_in_progress_resolved_closed_and_each_move_is_saved() {
    let fresh = Fresh::new();
    fresh.json(&["record", "create", "incident", "--title", "Mail is down"]);

    for state in ["in_progress", "resolved", "closed"] {
        assert_eq!(fresh.state_after_move("INC-1", state), state);
    }
    let history = fresh.json(&["record", "history", "INC-1"]);
    assert_eq!(history.as_array().map(Vec::len), Some(4), "{history}");
}

#[test]
fn a_change_moved_to_authorize_without_a_backout_plan_is_refused_naming_it() {
    let fresh = Fresh::new();
    fresh.json(&[
        "record",
        "create",
        "change",
        "--title",
        "Patch the mail server",
    ]);
    fresh.state_after_move("CHG-1", "assess");

    let stderr = fresh.refusal(&["record", "move", "CHG-1", "authorize"]);

    assert!(stderr.contains("backout_plan"), "{stderr}");
    fresh.json(&[
        "record",
        "set",
        "CHG-1",
        "--set",
        "backout_plan=Roll back the patch",
    ]);
    assert_eq!(fresh.state_after_move("CHG-1", "authorize"), "authorize");
}

#[test]
fn the_pack_files_are_in_the_form_trait_add_type_add_and_view_add_read() {
    let sandbox = Sandbox::new();
    let empty_database = sandbox.path("itil.db").display().to_string();
    let pack = Path::new(env!("CARGO_MANIFEST_DIR")).join("pack");
    let type_keys = [
        "incident",
        "problem",
        "change",
        "service_request",
        "release",
        "task",
    ];
    let traits = BASE_TRAITS.map(|key| ("trait", pack.join(format!("traits/{key}.toml"))));
    let types = type_keys.map(|key| ("type", pack.join(format!("types/{key}.toml"))));
    let views = DEFAULT_VIEWS.map(|key| ("view", pack.join(format!("views/{key}.toml"))));

    for (group, file) in traits.iter().chain(&types).chain(&views) {
        sandbox
            .itil()
            .args(["--db", &empty_database, group, "add"])
            .arg(file)
            .assert()
            .success();
    }
}
