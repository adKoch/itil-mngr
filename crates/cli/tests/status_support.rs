//! Shared by the `itil status` tests (TSK-039): a pack database made by `db init`, and `itil` run on it.

#![allow(dead_code)] // each test file uses a part of it

#[path = "support/mod.rs"]
mod support;

use std::process::Output;

use serde_json::Value;
use support::Sandbox;

pub const DEFAULT_VIEWS: [&str; 10] = [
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

/// A pack database made by `db init`, and `itil` run on it, as nobody or as a named user.
pub struct Status {
    sandbox: Sandbox,
    database: String,
}

impl Status {
    /// The sandbox's empty database: no traits, types or views.
    pub fn empty() -> Self {
        let sandbox = Sandbox::new();
        let database = sandbox.path("itil.db").display().to_string();
        Status { sandbox, database }
    }

    pub fn with_pack() -> Self {
        let sandbox = Sandbox::new();
        let database = sandbox.path("status.db").display().to_string();
        let status = Status { sandbox, database };
        status.succeeds(None, &["db", "init"]);
        status
    }

    /// INC-1, priority 1, assigned to adam; CHG-1, being implemented.
    pub fn with_work_of_adam() -> Self {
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

    pub fn run(&self, user: Option<&str>, arguments: &[&str]) -> Output {
        let mut command = self.sandbox.itil();
        if let Some(user) = user {
            command.env("ITIL_USER", user);
        }
        let command = command.args(["--db", &self.database]).args(arguments);
        command.output().expect("the binary runs")
    }

    pub fn succeeds(&self, user: Option<&str>, arguments: &[&str]) -> String {
        let output = self.run(user, arguments);
        assert!(output.status.success(), "{arguments:?}: {output:?}");
        String::from_utf8(output.stdout).expect("stdout is text")
    }

    /// The dashboard's views as `status --json` gives them.
    pub fn views(&self, user: Option<&str>) -> Vec<Value> {
        let printed = self.succeeds(user, &["--json", "status"]);
        let dashboard: Value = serde_json::from_str(&printed).expect("one JSON object");
        dashboard["views"]
            .as_array()
            .expect("a list of views")
            .clone()
    }
}

pub fn view<'v>(views: &'v [Value], key: &str) -> &'v Value {
    let found = views.iter().find(|view| view["key"] == key);
    found.unwrap_or_else(|| panic!("view {key} in {views:?}"))
}

pub fn record_keys(view: &Value) -> Vec<&str> {
    let records = view["records"].as_array().expect("the view has records");
    records
        .iter()
        .map(|record| record["key"].as_str().unwrap())
        .collect()
}
