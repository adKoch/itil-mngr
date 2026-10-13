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

    pub fn modes(&self) -> Value {
        self.json(&["builtin", "list"])["builtin"].clone()
    }
}

pub fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}
