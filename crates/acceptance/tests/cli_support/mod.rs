//! Black-box helper for the M2 tests: runs the built `itil` binary against a database file of its own, with HOME in a
//! temporary folder so the default database is never reached.
#![allow(dead_code)]

use std::path::PathBuf;

use assert_cmd::Command;
use serde_json::Value;
use tempfile::TempDir;

pub const PLANNED_WINDOW: &str = r#"
key = "planned_window"
name = "Planned window"
[[fields]]
name = "planned_start"
kind = "datetime"
[[fields]]
name = "planned_end"
kind = "datetime"
after = "planned_start"
[[fields]]
name = "backout_plan"
kind = "markdown"
"#;

pub const VENDOR: &str = r#"
key = "vendor"
name = "Vendor"
[[fields]]
name = "vendor_name"
kind = "text"
"#;

pub const CHANGE: &str = r#"
key = "change"
name = "Change"
prefix = "CHG"
trait_keys = ["planned_window", "vendor"]
[[own_fields]]
name = "change_type"
kind = "enum"
values = ["standard", "normal", "emergency"]
[[own_fields]]
name = "score"
kind = "number"
min = 1
max = 5
[workflow]
states = ["new", "assess", "authorize", "closed"]
transitions = [
  { from = "new", to = "assess" },
  { from = "assess", to = "authorize" },
  { from = "authorize", to = "closed" },
]
[required_on]
authorize = ["backout_plan", "planned_start"]
"#;

pub const INCIDENT: &str = r#"
key = "incident"
name = "Incident"
prefix = "INC"
trait_keys = []
[workflow]
states = ["new", "closed"]
transitions = [{ from = "new", to = "closed" }]
"#;

pub struct Itil {
    pub folder: TempDir,
    pub db: PathBuf,
}

pub struct Run {
    pub code: i32,
    pub stdout: String,
    pub stderr: String,
}

impl Run {
    pub fn json(&self) -> Value {
        serde_json::from_str(&self.stdout).expect("stdout is one JSON value")
    }
    pub fn error_json(&self) -> Value {
        serde_json::from_str(&self.stderr).expect("stderr is one JSON value")
    }
}

impl Itil {
    pub fn new() -> Self {
        let folder = TempDir::new().unwrap();
        let db = folder.path().join("m2.db");
        Itil { folder, db }
    }

    /// A database with the traits planned_window and vendor and the types change and incident.
    pub fn with_types() -> Self {
        let itil = Self::new();
        for (name, text) in [("pw.toml", PLANNED_WINDOW), ("vendor.toml", VENDOR)] {
            let file = itil.file(name, text);
            itil.ok(&["trait", "add", &file]);
        }
        for (name, text) in [("change.toml", CHANGE), ("incident.toml", INCIDENT)] {
            let file = itil.file(name, text);
            itil.ok(&["type", "add", &file]);
        }
        itil
    }

    pub fn file(&self, name: &str, text: &str) -> String {
        let path = self.folder.path().join(name);
        std::fs::write(&path, text).unwrap();
        path.display().to_string()
    }

    /// A bare command: HOME in the folder, no ITIL_DB, no --db.
    pub fn bare(&self) -> Command {
        let mut command = Command::cargo_bin("itil").expect("the itil binary is built");
        command
            .env("HOME", self.folder.path())
            .env_remove("XDG_DATA_HOME")
            .env_remove("ITIL_DB")
            .current_dir(self.folder.path());
        command
    }

    /// Commands other than `db` find an empty database (`db init --empty`) when no file is there yet,
    /// so these tests keep their own traits and types instead of the ITIL pack.
    pub fn run(&self, arguments: &[&str]) -> Run {
        if !self.db.exists() && !is_db_command(arguments) {
            self.create_empty_database();
        }
        self.run_as_is(arguments)
    }

    fn create_empty_database(&self) {
        let run = self.run_as_is(&["db", "init", "--empty"]);
        assert_eq!(run.code, 0, "db init --empty: {}", run.stderr);
    }

    fn run_as_is(&self, arguments: &[&str]) -> Run {
        let output = self
            .bare()
            .arg("--db")
            .arg(&self.db)
            .args(arguments)
            .output()
            .unwrap();
        Run {
            code: output.status.code().expect("exit code"),
            stdout: String::from_utf8(output.stdout).unwrap(),
            stderr: String::from_utf8(output.stderr).unwrap(),
        }
    }

    pub fn ok(&self, arguments: &[&str]) -> Run {
        let run = self.run(arguments);
        assert_eq!(run.code, 0, "{arguments:?}: {}", run.stderr);
        run
    }

    /// Runs `--json <arguments>` and parses stdout.
    pub fn ok_json(&self, arguments: &[&str]) -> Value {
        let mut all = vec!["--json"];
        all.extend_from_slice(arguments);
        self.ok(&all).json()
    }

    /// Expects exit code 1 and returns the run.
    pub fn refused(&self, arguments: &[&str]) -> Run {
        let run = self.run(arguments);
        assert_eq!(
            run.code, 1,
            "{arguments:?}: stdout {} stderr {}",
            run.stdout, run.stderr
        );
        assert!(
            run.stdout.is_empty(),
            "a refusal prints nothing on stdout: {}",
            run.stdout
        );
        run
    }
}

/// The command group is the first argument that is not an option (`--json db info`); the value of an
/// option such as `--title db` comes after the group, so it never counts.
fn is_db_command(arguments: &[&str]) -> bool {
    arguments
        .iter()
        .find(|argument| !argument.starts_with("--"))
        .is_some_and(|group| *group == "db")
}

/// Creates a change with change_type=normal.
pub fn change(itil: &Itil, title: &str) {
    itil.ok(&[
        "record",
        "create",
        "change",
        "--title",
        title,
        "--set",
        "change_type=normal",
    ]);
}

pub fn trait_file(key: &str, fields: &str) -> String {
    format!("key = \"{key}\"\nname = \"{key}\"\n{fields}")
}

pub fn field(name: &str, kind: &str, extra: &str) -> String {
    format!("[[fields]]\nname = \"{name}\"\nkind = \"{kind}\"\n{extra}\n")
}
