//! REQ-002 itil status, default views and views in packs (TSK-039, 045) through the binary.

mod v02_support;

use serde_json::Value;
use v02_support::Itil;

/// The pack's default views in dashboard order; `reserved` came with 0.3 (TSK-054).
const DEFAULT_VIEWS: [&str; 10] = [
    "mine",
    "group_queue",
    "urgent",
    "in_flight",
    "coming_up",
    "stale",
    "overdue",
    "recent",
    "known_errors",
    "reserved",
];

fn status_keys(json: &Value, view: &str) -> Vec<String> {
    json["views"]
        .as_array()
        .unwrap()
        .iter()
        .find(|v| v["key"] == view)
        .unwrap_or_else(|| panic!("view {view} in {json}"))["records"]
        .as_array()
        .unwrap_or_else(|| panic!("records of {view} in {json}"))
        .iter()
        .map(|r| r["key"].as_str().unwrap().to_string())
        .collect()
}

fn busy_database() -> Itil {
    let itil = Itil::with_pack();
    itil.ok(&["user", "add", "adam"]);
    itil.ok(&["group", "add", "dba"]);
    itil.ok(&["group", "add-member", "dba", "adam"]);
    itil.create(
        "incident",
        "mine",
        &["--assignee", "adam", "--set", "priority=3"],
    ); // INC-1
    itil.create("incident", "urgent", &["--set", "priority=1"]); // INC-2
    itil.create(
        "incident",
        "impact one",
        &["--set", "impact=1", "--set", "priority=4"],
    ); // INC-3
    itil.create(
        "incident",
        "queue",
        &["--group", "dba", "--set", "priority=3"],
    ); // INC-4
    itil.create("change", "building", &["--set", "change_type=normal"]); // CHG-1
    itil.create("incident", "closed urgent", &["--set", "priority=1"]); // INC-5
    itil.ok(&["record", "move", "INC-5", "cancelled"]);
    itil.ok(&["record", "set", "CHG-1", "--set", "backout_plan=undo"]);
    for s in ["assess", "authorize", "scheduled", "implement"] {
        itil.ok(&["record", "move", "CHG-1", s]);
    }
    itil.create("problem", "known", &["--set", "known_error=true"]); // PRB-1
    itil.create("problem", "unknown", &["--set", "known_error=false"]); // PRB-2
    itil
}

#[test]
fn status_prints_every_default_view_for_the_person_running_it() {
    let itil = busy_database();
    let keys: Vec<String> = itil.ok_json(&["view", "list"])["views"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v["key"].as_str().unwrap().to_string())
        .collect();
    assert_eq!(keys, DEFAULT_VIEWS);
    let json = itil.run_as(Some("adam"), &["--json", "status"]).json();
    assert_eq!(json["views"].as_array().unwrap().len(), 10);
    assert_eq!(status_keys(&json, "mine"), ["INC-1"]);
    assert_eq!(status_keys(&json, "group_queue"), ["INC-4"]);
    let urgent = status_keys(&json, "urgent");
    assert!(
        urgent.contains(&"INC-2".into())
            && urgent.contains(&"INC-3".into())
            && !urgent.contains(&"INC-5".into())
            && !urgent.contains(&"INC-1".into()),
        "{urgent:?}"
    );
    assert_eq!(status_keys(&json, "in_flight"), ["CHG-1"]);
    assert_eq!(status_keys(&json, "known_errors"), ["PRB-1"]);
    assert!(status_keys(&json, "overdue").is_empty());
    let text = itil.run_as(Some("adam"), &["status"]);
    assert_eq!(text.code, 0);
    assert!(
        text.stdout.contains("Mine (mine)")
            && text.stdout.contains("INC-1")
            && text.stdout.contains("no records"),
        "{}",
        text.stdout
    );
    // another person sees different "mine"
    let other = itil.run_as(Some("eve"), &["--json", "status"]).json();
    assert!(status_keys(&other, "mine").is_empty());
}

#[test]
fn the_dashboard_is_configurable_and_kept() {
    let itil = busy_database();
    itil.ok(&["status", "set", "mine", "urgent"]);
    let json = itil.run_as(Some("adam"), &["--json", "status"]).json();
    let keys: Vec<_> = json["views"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v["key"].as_str().unwrap().to_string())
        .collect();
    assert_eq!(keys, ["mine", "urgent"]);
    let again = itil.run_as(Some("adam"), &["--json", "status"]).json();
    assert_eq!(again["views"].as_array().unwrap().len(), 2);
    let run = itil.refused(&["status", "set", "nope"]);
    assert!(run.stderr.contains("nope"), "{}", run.stderr);
    assert_eq!(
        itil.run_as(Some("adam"), &["--json", "status"]).json()["views"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
}

#[test]
fn status_without_me_skips_views_that_need_me_with_a_note() {
    let itil = busy_database();
    let run = itil.run(&["status"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert!(
        run.stdout.contains("skipped") && run.stdout.contains("db set me"),
        "{}",
        run.stdout
    );
    assert!(
        run.stdout.contains("INC-2"),
        "views without me still show: {}",
        run.stdout
    );
    let json = itil.run(&["--json", "status"]).json();
    let mine = json["views"]
        .as_array()
        .unwrap()
        .iter()
        .find(|v| v["key"] == "mine")
        .unwrap();
    assert!(
        mine.get("skipped").is_some() && mine.get("records").is_none(),
        "{mine}"
    );
}

#[test]
fn views_travel_in_a_pack_file() {
    let source = busy_database();
    let file = source.file("setup.toml", "");
    source.ok(&["pack", "export", &file]);
    let text = std::fs::read_to_string(&file).unwrap();
    assert_eq!(text.matches("[[views]]").count(), 10);
    let target = Itil::empty();
    target.ok(&["pack", "import", &file]);
    assert_eq!(
        source.ok_json(&["view", "list"]),
        target.ok_json(&["view", "list"])
    );
    for key in ["mine", "urgent", "overdue"] {
        assert_eq!(
            source.ok_json(&["view", "show", key]),
            target.ok_json(&["view", "show", key])
        );
    }
    let again = target.ok(&["pack", "import", &file]);
    assert!(
        again.stdout.contains("unchanged view mine"),
        "{}",
        again.stdout
    );
    assert!(!again.stdout.contains("added view"), "{}", again.stdout);
}

#[test]
fn an_import_with_a_conflicting_view_or_unknown_field_writes_nothing() {
    let source = busy_database();
    let file = source.file("setup.toml", "");
    source.ok(&["pack", "export", &file]);
    let target = Itil::empty();
    let other = target.file(
        "mine.toml",
        "key = \"mine\"\nname = \"Different\"\n[query]\ncategories = [\"new\"]\n",
    );
    target.ok(&["view", "add", &other]);
    let run = target.refused(&["pack", "import", &file]);
    assert!(run.stderr.contains("mine"), "{}", run.stderr);
    assert!(
        target.ok_json(&["type", "list"])["types"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    assert!(
        target.ok_json(&["trait", "list"])["traits"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    assert_eq!(
        target.ok_json(&["view", "list"])["views"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    // a view naming a field the database lacks
    let lacking = target.file(
        "lacking.toml",
        "[[views]]\nkey = \"needs_priority\"\nname = \"N\"\n[views.query]\nconditions = [{ on = { field = \"priority\" }, test = { le = 2 } }]\n",
    );
    let empty = Itil::empty();
    let run = empty.refused(&["pack", "import", &lacking]);
    assert!(
        run.stderr.contains("needs_priority") || run.stderr.contains("priority"),
        "{}",
        run.stderr
    );
    assert!(
        empty.ok_json(&["view", "list"])["views"]
            .as_array()
            .unwrap()
            .is_empty()
    );
}
