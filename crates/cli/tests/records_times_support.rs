//! Shared by the typed-time binary tests: a pack database the binary creates, and `itil` run on it at a fixed time
//! and zone, Wednesday 2026-11-18 10:15 in Warsaw (`ITIL_NOW` and a POSIX `TZ`, so no zoneinfo file is needed).

#![allow(dead_code)] // each test file uses a part of it

#[path = "support/mod.rs"]
mod support;

use std::path::PathBuf;
use std::process::Output;

use assert_cmd::Command;
use serde_json::Value;
use support::Sandbox;

pub const NOW: &str = "2026-11-18T09:15:00Z";
pub const WARSAW: &str = "CET-1CEST,M3.5.0,M10.5.0/3";

pub struct Itil {
    sandbox: Sandbox,
    database: PathBuf,
}

impl Itil {
    /// A database the binary creates with the ITIL pack on its first command.
    pub fn with_pack() -> Self {
        let sandbox = Sandbox::new();
        let database = sandbox.path("times.db");
        Itil { sandbox, database }
    }

    /// `itil` on the database at the clock's wall time, in the zone `TZ` names.
    pub fn on_the_clock(&self, arguments: &[&str]) -> Command {
        let mut command = self.sandbox.itil();
        command
            .env("TZ", WARSAW)
            .arg("--db")
            .arg(&self.database)
            .args(arguments);
        command
    }

    /// `itil` on the database at the fixed time.
    pub fn command(&self, arguments: &[&str]) -> Command {
        let mut command = self.on_the_clock(arguments);
        command.env("ITIL_NOW", NOW);
        command
    }

    pub fn run(&self, arguments: &[&str]) -> Output {
        self.command(arguments).output().expect("the binary runs")
    }

    /// Runs the command, expects success and returns its text output.
    pub fn succeeds(&self, arguments: &[&str]) -> String {
        let output = self.run(arguments);
        assert!(output.status.success(), "{arguments:?}: {output:?}");
        text(&output.stdout)
    }

    /// Writes a file in the sandbox and returns its path.
    pub fn write(&self, name: &str, contents: &str) -> PathBuf {
        let path = self.sandbox.path(name);
        std::fs::write(&path, contents).expect("the file is written");
        path
    }

    /// Runs the command with `--json`, expects success and returns what it printed.
    pub fn json(&self, arguments: &[&str]) -> Value {
        let output = self.run(&[&["--json"], arguments].concat());
        assert!(output.status.success(), "{arguments:?}: {output:?}");
        serde_json::from_slice(&output.stdout).expect("stdout is one JSON value")
    }

    /// Creates a change with the given options and returns its key.
    pub fn create_change(&self, options: &[&str]) -> String {
        let created =
            self.json(&[&["record", "create", "change", "--title", "X"], options].concat());
        created["key"]
            .as_str()
            .expect("the record has a key")
            .to_owned()
    }

    /// The record as `record show --json` prints it.
    pub fn record(&self, key: &str) -> Value {
        self.json(&["record", "show", key])["record"].clone()
    }

    /// The keys `record list --json` prints for the options.
    pub fn listed(&self, options: &[&str]) -> Vec<String> {
        let listed = self.json(&[&["record", "list"], options].concat());
        listed
            .as_array()
            .expect("a list of records")
            .iter()
            .map(|record| record["key"].as_str().expect("a key").to_owned())
            .collect()
    }
}

pub fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}
