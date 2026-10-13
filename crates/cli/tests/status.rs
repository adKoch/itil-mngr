//! TSK-039: `itil status` prints the dashboard, and a new pack database ships the default views (REQ-002 §2.6).

mod support;

use std::process::Output;

use serde_json::Value;
use support::Sandbox;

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

/// A pack database made by `db init`, and `itil` run on it, as nobody or as a named user.
struct Status {
    sandbox: Sandbox,
    database: String,
}

impl Status {
    fn with_pack() -> Self {
        let sandbox = Sandbox::new();
        let database = sandbox.path("status.db").display().to_string();
        let status = Status { sandbox, database };
        status.succeeds(None, &["db", "init"]);
        status
    }

    /// INC-1, priority 1, assigned to adam; CHG-1, being implemented.
    fn with_work_of_adam() -> Self {
        let status = Status::with_pack();
        let incident = ["--set", "priority=1", "--assignee", "adam"];
        status.succeeds(
            None,
            &["record", "create", "incident", "--title", "Mail down"],
        );
        status.succeeds(None, &[&["record", "set", "INC-1"][..], &incident].concat());
        status.succeeds(None, &["record", "create", "change", "--title", "Patch"]);
        let backout = ["record", "set", "CHG-1", "--set", "backout_plan=Undo"];
        status.succeeds(None, &backout);
        for state in ["assess", "authorize", "scheduled", "implement"] {
            status.succeeds(None, &["record", "move", "CHG-1", state]);
        }
        status
    }

    fn run(&self, user: Option<&str>, arguments: &[&str]) -> Output {
        let mut command = self.sandbox.itil();
        if let Some(user) = user {
            command.env("ITIL_USER", user);
        }
        let command = command.args(["--db", &self.database]).args(arguments);
        command.output().expect("the binary runs")
    }

    fn succeeds(&self, user: Option<&str>, arguments: &[&str]) -> String {
        let output = self.run(user, arguments);
        assert!(output.status.success(), "{arguments:?}: {output:?}");
        String::from_utf8(output.stdout).expect("stdout is text")
    }

    /// The dashboard's views as `status --json` gives them.
    fn views(&self, user: Option<&str>) -> Vec<Value> {
        let printed = self.succeeds(user, &["--json", "status"]);
        let dashboard: Value = serde_json::from_str(&printed).expect("one JSON object");
        dashboard["views"]
            .as_array()
            .expect("a list of views")
            .clone()
    }
}

fn view<'v>(views: &'v [Value], key: &str) -> &'v Value {
    let found = views.iter().find(|view| view["key"] == key);
    found.unwrap_or_else(|| panic!("view {key} in {views:?}"))
}

fn record_keys(view: &Value) -> Vec<&str> {
    let records = view["records"].as_array().expect("the view has records");
    records
        .iter()
        .map(|record| record["key"].as_str().unwrap())
        .collect()
}

#[test]
fn the_dashboard_prints_each_view_with_the_records_it_finds() {
    let status = Status::with_work_of_adam();

    let printed = status.succeeds(Some("adam"), &["status"]);
    let views = status.views(Some("adam"));

    assert!(printed.contains("Mine (mine)\n  INC-1  new"), "{printed}");
    assert!(
        printed.contains("In flight (in_flight)\n  CHG-1"),
        "{printed}"
    );
    assert_eq!(record_keys(view(&views, "mine")), ["INC-1"]);
    assert_eq!(record_keys(view(&views, "urgent")), ["INC-1"]);
    assert_eq!(record_keys(view(&views, "in_flight")), ["CHG-1"]);
    assert_eq!(view(&views, "urgent")["name"], "Urgent");
}

#[test]
fn a_new_pack_database_has_the_default_views_and_the_dashboard_shows_them_in_order() {
    let status = Status::with_pack();

    let listed: Value = serde_json::from_str(&status.succeeds(None, &["--json", "view", "list"]))
        .expect("one JSON object");
    let views = status.views(Some("adam"));

    let keys_of = |views: &[Value]| -> Vec<String> {
        views
            .iter()
            .map(|view| view["key"].as_str().unwrap().to_owned())
            .collect()
    };
    assert_eq!(keys_of(listed["views"].as_array().unwrap()), DEFAULT_VIEWS);
    assert_eq!(keys_of(&views), DEFAULT_VIEWS);
}

#[test]
fn a_view_without_records_says_so_and_views_needing_me_are_skipped_without_me() {
    let status = Status::with_work_of_adam();

    let printed = status.succeeds(None, &["status"]);
    let views = status.views(None);

    assert!(
        printed.contains("Known errors (known_errors)\n  no records"),
        "{printed}"
    );
    assert!(
        printed.contains("Mine (mine)\n  skipped: it compares with me"),
        "{printed}"
    );
    assert!(
        printed.ends_with("set ITIL_USER or run `itil db set me <user>`\n"),
        "{printed}"
    );
    for needs_me in ["mine", "group_queue"] {
        let skipped = view(&views, needs_me);
        assert!(skipped["skipped"].is_string(), "{skipped}");
        assert!(skipped.get("records").is_none(), "{skipped}");
    }
    assert_eq!(
        record_keys(view(&views, "known_errors")),
        Vec::<&str>::new()
    );
}

#[test]
fn my_groups_queue_lists_the_unassigned_records_of_the_groups_of_me() {
    let status = Status::with_pack();
    status.succeeds(None, &["user", "add", "adam"]);
    status.succeeds(None, &["group", "add", "dba"]);
    status.succeeds(None, &["group", "add-member", "dba", "adam"]);
    let to_dba = ["--group", "dba"];
    let create = ["record", "create", "incident", "--title"];
    status.succeeds(None, &[&create[..], &["Disk full"], &to_dba].concat());
    status.succeeds(
        None,
        &[&create[..], &["Locks"], &to_dba, &["--assignee", "adam"]].concat(),
    );

    let views = status.views(Some("adam"));

    assert_eq!(record_keys(view(&views, "group_queue")), ["INC-1"]);
}

#[test]
fn a_database_without_views_says_the_dashboard_is_empty() {
    let sandbox = Sandbox::new();

    let output = sandbox
        .itil()
        .args(["--db", "itil.db", "status"])
        .output()
        .unwrap();

    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "no views in the dashboard\n"
    );
}
