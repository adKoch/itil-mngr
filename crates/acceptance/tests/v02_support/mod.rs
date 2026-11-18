//! Helper for the 0.2 binary tests: `itil` on a database file of its own (the ITIL pack unless said otherwise),
//! HOME in a temporary folder, `ITIL_USER` removed unless a test gives it.
#![allow(dead_code)]

use std::path::{Path, PathBuf};

use assert_cmd::Command;
use rusqlite::Connection;
use serde_json::Value;
use tempfile::TempDir;

pub struct Run {
    pub code: i32,
    pub stdout: String,
    pub stderr: String,
}

impl Run {
    pub fn json(&self) -> Value {
        serde_json::from_str(&self.stdout).expect("stdout is one JSON value")
    }
}

pub struct Itil {
    pub folder: TempDir,
    pub db: PathBuf,
}

impl Itil {
    pub fn with_pack() -> Self {
        let itil = Self::bare();
        itil.ok(&["db", "init"]);
        itil
    }

    pub fn empty() -> Self {
        let itil = Self::bare();
        itil.ok(&["db", "init", "--empty"]);
        itil
    }

    /// A copy of a real database made by the released 0.1.0 binary (schema 4, the old `assignment` trait):
    /// INC-1 (assignee adam, group dba, priority 2, pg-main-01), CHG-1 (assignee bob, pg-main-01), INC-2 (auth-01).
    pub fn from_v01() -> Self {
        let itil = Self::bare();
        std::fs::copy(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/v01.db"),
            &itil.db,
        )
        .unwrap();
        itil
    }

    fn bare() -> Self {
        let folder = TempDir::new().unwrap();
        let db = folder.path().join("v02.db");
        Itil { folder, db }
    }

    pub fn file(&self, name: &str, text: &str) -> String {
        let path = self.folder.path().join(name);
        std::fs::write(&path, text).unwrap();
        path.display().to_string()
    }

    pub fn run_as(&self, user: Option<&str>, arguments: &[&str]) -> Run {
        let mut command = Command::cargo_bin("itil").expect("the itil binary is built");
        command
            .env("HOME", self.folder.path())
            .env_remove("XDG_DATA_HOME")
            .env_remove("ITIL_DB")
            .env_remove("ITIL_USER")
            .current_dir(self.folder.path());
        if let Some(user) = user {
            command.env("ITIL_USER", user);
        }
        let output = command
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

    pub fn run(&self, arguments: &[&str]) -> Run {
        self.run_as(None, arguments)
    }

    pub fn ok(&self, arguments: &[&str]) -> Run {
        let run = self.run(arguments);
        assert_eq!(run.code, 0, "{arguments:?}: {}", run.stderr);
        run
    }

    pub fn ok_as(&self, user: &str, arguments: &[&str]) -> Run {
        let run = self.run_as(Some(user), arguments);
        assert_eq!(run.code, 0, "{arguments:?}: {}", run.stderr);
        run
    }

    pub fn ok_json(&self, arguments: &[&str]) -> Value {
        let mut all = vec!["--json"];
        all.extend_from_slice(arguments);
        self.ok(&all).json()
    }

    pub fn refused(&self, arguments: &[&str]) -> Run {
        let run = self.run(arguments);
        assert_eq!(
            run.code, 1,
            "{arguments:?}: out {} err {}",
            run.stdout, run.stderr
        );
        assert!(run.stdout.is_empty(), "stdout: {}", run.stdout);
        run
    }

    /// The keys a `record list` (any options) prints, in order.
    pub fn keys(&self, arguments: &[&str]) -> Vec<String> {
        self.keys_as(None, arguments)
    }

    pub fn keys_as(&self, user: Option<&str>, arguments: &[&str]) -> Vec<String> {
        let mut all = vec!["--json", "record", "list"];
        all.extend_from_slice(arguments);
        let run = self.run_as(user, &all);
        assert_eq!(run.code, 0, "{arguments:?}: {}", run.stderr);
        run.json()
            .as_array()
            .expect("an array")
            .iter()
            .map(|r| r["key"].as_str().unwrap().to_string())
            .collect()
    }

    pub fn create(&self, type_key: &str, title: &str, extra: &[&str]) -> String {
        let mut all = vec!["record", "create", type_key, "--title", title];
        all.extend_from_slice(extra);
        self.ok(&all).stdout.trim().to_string()
    }

    pub fn sql(&self) -> Connection {
        Connection::open(&self.db).unwrap()
    }

    /// The kinds of the events in the log, oldest first (record events carry their record).
    pub fn event_kinds(&self) -> Vec<String> {
        let connection = self.sql();
        let mut statement = connection
            .prepare("SELECT kind FROM events ORDER BY id")
            .unwrap();
        statement
            .query_map([], |row| row.get::<_, String>(0))
            .unwrap()
            .map(|r| r.unwrap())
            .collect()
    }
}
