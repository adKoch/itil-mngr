//! Shared by the built-in trait binary tests: a database the binary creates with `db init`, and `itil` run on it.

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
    /// A database created by `db init` with the given options: the pack, or none with `--empty`.
    pub fn initialized(options: &[&str]) -> Self {
        let sandbox = Sandbox::new();
        let database = sandbox.path("builtin.db");
        let itil = Itil { sandbox, database };
        itil.json(&[&["db", "init"], options].concat());
        itil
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

    /// Runs the command with `--json`, expects success and returns what it printed.
    pub fn json(&self, arguments: &[&str]) -> Value {
        let output = self.run(&[&["--json"], arguments].concat());
        assert!(output.status.success(), "{arguments:?}: {output:?}");
        serde_json::from_slice(&output.stdout).expect("stdout is one JSON object")
    }

    /// Runs the command, expects success and returns its stdout.
    pub fn succeeds(&self, arguments: &[&str]) -> String {
        let output = self.run(arguments);
        assert!(output.status.success(), "{arguments:?}: {output:?}");
        text(&output.stdout)
    }

    /// A pack database with an incident, INC-1, assigned to adam in dba and due on 2026-11-01 at noon.
    pub fn with_assigned_incident() -> Self {
        let itil = Itil::initialized(&[]);
        let values = [
            "--assignee",
            "adam",
            "--group",
            "dba",
            "--due",
            "2026-11-01T12:00Z",
        ];
        itil.succeeds(
            &[
                &["record", "create", "incident", "--title", "X"],
                &values[..],
            ]
            .concat(),
        );
        itil
    }

    pub fn modes(&self) -> Value {
        self.json(&["builtin", "list"])["builtin"].clone()
    }

    /// The built-in values of a record as `record show --json` prints them.
    pub fn builtin_of(&self, record: &str) -> Value {
        self.json(&["record", "show", record])["record"]["builtin"].clone()
    }

    /// The changes of a record's history after its creation, without their times.
    pub fn changes_of(&self, record: &str) -> Vec<String> {
        let history = self.succeeds(&["record", "history", record]);
        history
            .lines()
            .skip(1)
            .map(|line| {
                line.split_once("  ")
                    .expect("a time, then the change")
                    .1
                    .to_owned()
            })
            .collect()
    }
}

pub fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}
