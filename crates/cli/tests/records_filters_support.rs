//! Shared by the `record list` filter tests (TSK-036): a pack database made by `db init`, scope on, with four
//! records that differ in every value a filter tests, and `itil` run on it.

#![allow(dead_code)] // each test file uses a part of it

#[path = "support/mod.rs"]
mod support;

use std::path::PathBuf;
use std::process::Output;

use serde_json::Value;
use support::Sandbox;

pub struct Itil {
    sandbox: Sandbox,
    database: PathBuf,
}

impl Itil {
    /// Created in this order, so PRB-1 was updated last:
    /// - INC-1 "Checkout down": priority 1, pg-main-01, tag prod, adam, scope checkout, due 2026-11-01, in_progress;
    /// - INC-2 "Slow queries": priority 3, pg-main-01;
    /// - INC-3 "Checkout slow": priority 2, web-01, tag prod;
    /// - PRB-1 "Disk fills up": priority 2, pg-main-01.
    pub fn with_four_records() -> Self {
        let itil = Itil::with_scope_checkout();
        itil.create("incident", "Checkout down", &CHECKOUT_DOWN);
        itil.succeeds(&["record", "move", "INC-1", "in_progress"]);
        itil.create("incident", "Slow queries", &SLOW_QUERIES);
        itil.create("incident", "Checkout slow", &CHECKOUT_SLOW);
        itil.create("problem", "Disk fills up", &DISK_FILLS_UP);
        itil
    }

    fn with_scope_checkout() -> Self {
        let sandbox = Sandbox::new();
        let database = sandbox.path("filters.db");
        let itil = Itil { sandbox, database };
        itil.succeeds(&["db", "init"]);
        itil.succeeds(&["builtin", "set", "scope", "on"]);
        itil.succeeds(&["scope", "add", "checkout", "--name", "Checkout"]);
        itil
    }

    fn create(&self, type_key: &str, title: &str, options: &[&str]) {
        let command = ["record", "create", type_key, "--title", title];
        self.succeeds(&[&command[..], options].concat());
    }

    pub fn run(&self, arguments: &[&str]) -> Output {
        self.sandbox
            .itil()
            .arg("--db")
            .arg(&self.database)
            .args(arguments)
            .output()
            .expect("the binary runs")
    }

    /// Runs the command, expects success and returns its stdout.
    pub fn succeeds(&self, arguments: &[&str]) -> String {
        let output = self.run(arguments);
        assert!(output.status.success(), "{arguments:?}: {output:?}");
        String::from_utf8(output.stdout).expect("stdout is text")
    }

    /// The keys `record list --json` gives with these options.
    pub fn keys_listed(&self, options: &[&str]) -> Vec<String> {
        let command = [&["--json", "record", "list"], options].concat();
        let listed: Value = serde_json::from_str(&self.succeeds(&command)).expect("one JSON value");
        let records = listed.as_array().expect("the list is a JSON array");
        let key = |record: &Value| record["key"].as_str().expect("a key").to_owned();
        records.iter().map(key).collect()
    }

    /// The exit code and stderr of a command that is expected to fail.
    pub fn refusal(&self, arguments: &[&str]) -> (Option<i32>, String) {
        let output = self.run(arguments);
        let stderr = String::from_utf8(output.stderr).expect("stderr is text");
        (output.status.code(), stderr)
    }
}

const CHECKOUT_DOWN: [&str; 12] = [
    "--set",
    "priority=1",
    "--set",
    "configuration_item=pg-main-01",
    "--tag",
    "prod",
    "--assignee",
    "adam",
    "--scope",
    "checkout",
    "--due",
    "2026-11-01T12:00Z",
];
const SLOW_QUERIES: [&str; 4] = [
    "--set",
    "priority=3",
    "--set",
    "configuration_item=pg-main-01",
];
const CHECKOUT_SLOW: [&str; 6] = [
    "--set",
    "priority=2",
    "--set",
    "configuration_item=web-01",
    "--tag",
    "prod",
];
const DISK_FILLS_UP: [&str; 4] = [
    "--set",
    "priority=2",
    "--set",
    "configuration_item=pg-main-01",
];
