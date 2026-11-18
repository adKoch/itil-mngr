//! TSK-047: views that compare with a time relative to when they run, and with the groups of me (REQ-002 §2.6).
//! The binary reads the clock, so record times are written relative to the time the test runs.

mod records_filters_support;

use jiff::{SignedDuration, Timestamp};
use records_filters_support::Itil;
use tempfile::TempDir;

/// Records due before now.
const OVERDUE: &str = r#"
key = "late"
name = "Overdue"
query = { conditions = [{ on = { builtin = "due" }, test = { lt = { now = "0s" } } }] }
"#;

/// Changes whose planned start is between now and 7 days on.
const COMING_UP: &str = r#"
key = "next_week"
name = "Coming up"
[query]
types = ["change"]
conditions = [
    { on = { field = "planned_start" }, test = { ge = { now = "0s" } } },
    { on = { field = "planned_start" }, test = { lt = { now = "7d" } } },
]
"#;

/// Records updated within the last 24 hours.
const RECENT: &str = r#"
key = "last_day"
name = "Recent"
query = { conditions = [{ on = "updated", test = { ge = { now = "-24h" } } }] }
"#;

const MY_GROUPS: &str = r#"
key = "my_groups"
name = "My groups' queue"
query = { conditions = [{ on = { builtin = "assignment_group" }, test = "my_groups" }] }
"#;

/// Adds the view from a file written in a folder of its own, apart from the database's sandbox.
fn add_view(itil: &Itil, text: &str) {
    let folder = TempDir::new().expect("a temporary folder can be created");
    let path = folder.path().join("view.toml");
    std::fs::write(&path, text).expect("the view file is written");
    itil.succeeds(&["view", "add", &path.display().to_string()]);
}

/// The time this many hours from when the test runs, as `--due` and datetime fields take it.
fn hours_from_now(hours: i64) -> String {
    let offset = SignedDuration::from_hours(hours);
    Timestamp::now().checked_add(offset).unwrap().to_string()
}

#[test]
fn an_overdue_view_lists_the_records_due_before_it_runs() {
    let itil = Itil::with_four_records();
    itil.succeeds(&["record", "set", "INC-1", "--due", &hours_from_now(-1)]);
    itil.succeeds(&["record", "set", "INC-2", "--due", &hours_from_now(1)]);
    add_view(&itil, OVERDUE);

    assert_eq!(itil.keys_listed(&["--view", "late"]), ["INC-1"]);
}

#[test]
fn a_coming_up_view_lists_changes_planned_to_start_within_7_days() {
    let itil = Itil::with_four_records();
    for (title, hours) in [("Past", -1), ("Soon", 72), ("Later", 240)] {
        let planned_start = format!("planned_start={}", hours_from_now(hours));
        let command = ["record", "create", "change", "--title", title, "--set"];
        itil.succeeds(&[&command[..], &[planned_start.as_str()]].concat());
    }
    add_view(&itil, COMING_UP);

    assert_eq!(itil.keys_listed(&["--view", "next_week"]), ["CHG-2"]);
}

#[test]
fn a_recent_view_lists_the_records_updated_in_the_last_24_hours() {
    let itil = Itil::with_four_records();
    add_view(&itil, RECENT);

    let listed = itil.keys_listed(&["--view", "last_day"]);

    assert_eq!(listed, ["INC-1", "INC-2", "INC-3", "PRB-1"]);
}

#[test]
fn a_my_groups_view_lists_the_records_of_my_groups_and_needs_me() {
    let itil = Itil::with_four_records();
    itil.succeeds(&["user", "add", "adam"]);
    for (group, record) in [("dba", "INC-1"), ("ops", "INC-3"), ("web", "PRB-1")] {
        itil.succeeds(&["group", "add", group]);
        itil.succeeds(&["record", "set", record, "--group", group]);
    }
    itil.succeeds(&["group", "add-member", "dba", "adam"]);
    itil.succeeds(&["group", "add-member", "ops", "adam"]);
    add_view(&itil, MY_GROUPS);

    let (code, stderr) = itil.refusal(&["record", "list", "--view", "my_groups"]);
    itil.succeeds(&["db", "set", "me", "adam"]);

    assert_eq!(code, Some(1));
    assert!(
        stderr.contains("view \"my_groups\" compares with me, who is not set"),
        "{stderr}"
    );
    assert!(stderr.contains("itil db set me <user>"), "{stderr}");
    assert_eq!(
        itil.keys_listed(&["--view", "my_groups"]),
        ["INC-1", "INC-3"]
    );
}

#[test]
fn a_view_with_an_unreadable_relative_time_or_my_groups_on_a_time_is_refused_when_added() {
    let itil = Itil::with_four_records();
    let unreadable = RECENT.replace("-24h", "yesterday");
    let on_a_time = MY_GROUPS.replace("assignment_group", "due");
    let folder = TempDir::new().expect("a temporary folder can be created");

    for (text, named) in [
        (
            unreadable,
            "view \"last_day\": updated_at: {\"now\":\"yesterday\"} is no time relative to now",
        ),
        (
            on_a_time,
            "view \"my_groups\": due: expected a value of kind datetime",
        ),
    ] {
        let path = folder.path().join("view.toml");
        std::fs::write(&path, text).expect("the view file is written");
        let (code, stderr) = itil.refusal(&["view", "add", &path.display().to_string()]);
        assert_eq!(code, Some(1), "{stderr}");
        assert!(stderr.contains(named), "{stderr}");
    }
    let listed = itil.succeeds(&["view", "list"]);
    assert_eq!(
        listed.lines().count(),
        10,
        "only the pack's views: {listed}"
    );
}
