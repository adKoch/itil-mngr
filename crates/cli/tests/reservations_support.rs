//! Shared by the reservation binary tests: a pack database the binary creates with one resource, RES-1, and `itil`
//! run on it as a user at a fixed time in UTC (`ITIL_NOW`, `TZ=UTC`), 2026-11-18 09:15.

#![allow(dead_code)] // each test file uses a part of it

#[path = "support/mod.rs"]
mod support;

use std::path::PathBuf;
use std::process::Output;

use assert_cmd::Command;
use serde_json::Value;
use support::Sandbox;

pub const NOW: &str = "2026-11-18T09:15:00Z";
pub const IN_AN_HOUR: &str = "2026-11-18T10:15:00Z";
pub const IN_TWO_HOURS: &str = "2026-11-18T11:15:00Z";
/// Europe/Warsaw as a POSIX rule, so the tests need no zone files: UTC+1 in November.
pub const WARSAW: &str = "CET-1CEST,M3.5.0,M10.5.0/3";

pub struct Itil {
    sandbox: Sandbox,
    database: PathBuf,
}

impl Itil {
    /// A pack database holding the resource RES-1.
    pub fn with_resource() -> Self {
        let sandbox = Sandbox::new();
        let database = sandbox.path("reservations.db");
        let itil = Itil { sandbox, database };
        let created = itil.as_user(
            "adam",
            NOW,
            &["record", "create", "resource", "--title", "db"],
        );
        assert_eq!(text(&created.stdout).trim(), "RES-1", "{created:?}");
        itil
    }

    /// `itil` on the database at the time, with no me named.
    pub fn command(&self, now: &str, arguments: &[&str]) -> Command {
        let mut command = self.sandbox.itil();
        command
            .env("TZ", "UTC")
            .env("ITIL_NOW", now)
            .arg("--db")
            .arg(&self.database)
            .args(arguments);
        command
    }

    /// Runs the command as the user (`ITIL_USER`) at the time.
    pub fn as_user(&self, user: &str, now: &str, arguments: &[&str]) -> Output {
        let mut command = self.command(now, arguments);
        command.env("ITIL_USER", user);
        command.output().expect("the binary runs")
    }

    /// Reserves RES-1 as the user at the time with the options, expects success and returns the new key.
    pub fn reserve(&self, user: &str, now: &str, options: &[&str]) -> String {
        let output = self.as_user(user, now, &[&["reserve", "RES-1"], options].concat());
        assert!(output.status.success(), "{options:?}: {output:?}");
        text(&output.stdout).trim().to_owned()
    }

    /// The record as `record show --json` prints it.
    pub fn record(&self, key: &str) -> Value {
        let output = self.as_user("adam", NOW, &["--json", "record", "show", key]);
        assert!(output.status.success(), "{key}: {output:?}");
        let shown: Value = serde_json::from_slice(&output.stdout).expect("stdout is JSON");
        shown["record"].clone()
    }
}

pub fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}
