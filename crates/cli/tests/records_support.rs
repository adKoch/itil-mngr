//! Shared by the record binary tests: a database file with the type "change" and the type "task", set up through
//! the storage crate, and a sandbox that runs `itil` against it.

#![allow(dead_code)] // each test file uses a part of it

#[path = "support/mod.rs"]
mod support;

use std::path::PathBuf;

use assert_cmd::Command;
use kernel::{FieldDefinition, FieldKind, RecordType, Trait, Workflow};
use serde_json::Value;
use storage::Database;
use support::Sandbox;

const SETUP_TIME: &str = "2026-10-11T09:00:00Z";

pub struct Itil {
    sandbox: Sandbox,
    database: PathBuf,
}

impl Itil {
    pub fn with_change_and_task_types() -> Self {
        let sandbox = Sandbox::new();
        let database = sandbox.path("records.db");
        define_types(&database);
        Itil { sandbox, database }
    }

    pub fn command(&self, arguments: &[&str]) -> Command {
        let mut command = self.sandbox.itil();
        command.arg("--db").arg(&self.database).args(arguments);
        command
    }

    /// Runs the command, expects success and returns its stdout.
    pub fn succeeds(&self, arguments: &[&str]) -> String {
        let output = self
            .command(arguments)
            .assert()
            .success()
            .get_output()
            .clone();
        String::from_utf8(output.stdout).expect("stdout is text")
    }

    pub fn succeeds_with_json(&self, arguments: &[&str]) -> Value {
        let mut all = vec!["--json"];
        all.extend_from_slice(arguments);
        serde_json::from_str(&self.succeeds(&all)).expect("stdout is one JSON value")
    }

    /// The test database through the storage crate, to seed many records quickly.
    pub fn storage(&self) -> Database {
        Database::open(&self.database).expect("the database opens")
    }

    /// A change in the state assess, planned from 2026-11-01 to 2026-11-02.
    pub fn with_planned_change(self) -> Self {
        self.succeeds(&[
            "record",
            "create",
            "change",
            "--title",
            "Upgrade DB",
            "--set",
            "change_type=normal",
            "--set",
            "planned_start=2026-11-01T09:00Z",
            "--set",
            "planned_end=2026-11-02T09:00Z",
        ]);
        self.succeeds(&["record", "move", "CHG-1", "assess"]);
        self
    }
}

fn define_types(path: &std::path::Path) {
    let mut database = Database::open(path).expect("the database opens");
    for new_trait in [planned_window(), change_plans()] {
        database
            .add_trait(new_trait, SETUP_TIME)
            .expect("the trait is added");
    }
    for record_type in [change_type(), task_type()] {
        database
            .add_type(record_type, SETUP_TIME)
            .expect("the type is added");
    }
}

fn planned_window() -> Trait {
    Trait::new("planned_window", "Planned window")
        .with_field(FieldDefinition::new("planned_start", FieldKind::Datetime))
        .with_field(FieldDefinition::new("planned_end", FieldKind::Datetime).after("planned_start"))
}

fn change_plans() -> Trait {
    Trait::new("change_plans", "Change plans")
        .with_field(FieldDefinition::new("backout_plan", FieldKind::Text))
}

fn change_type() -> RecordType {
    let workflow = Workflow::chain(&["new", "assess", "authorize", "closed"]);
    RecordType::new("change", "Change", "CHG", workflow)
        .with_trait("planned_window")
        .with_trait("change_plans")
        .with_field(
            FieldDefinition::new("change_type", FieldKind::Enum).with_values(&[
                "standard",
                "normal",
                "emergency",
            ]),
        )
        .requiring_on("authorize", &["backout_plan"])
}

fn task_type() -> RecordType {
    RecordType::new("task", "Task", "TSK", Workflow::chain(&["open", "done"]))
        .with_field(FieldDefinition::new("effort", FieldKind::Number))
}
