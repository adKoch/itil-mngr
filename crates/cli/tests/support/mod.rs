//! Shared by the binary tests: a temporary folder that stands in for the owner's home, so no test
//! reaches the default database path.

#![allow(dead_code)] // each test file uses a part of it

use std::path::PathBuf;

use assert_cmd::Command;
use storage::Database;
use tempfile::TempDir;

pub struct Sandbox {
    folder: TempDir,
}

impl Sandbox {
    /// The sandbox holds an empty database, `itil.db` (no traits, no types), so tests of the command
    /// groups set up their own definitions; a file the binary creates gets the ITIL pack.
    pub fn new() -> Self {
        let sandbox = Self {
            folder: TempDir::new().expect("a temporary folder can be created"),
        };
        Database::open(&sandbox.path("itil.db")).expect("an empty database can be created");
        sandbox
    }

    /// `itil` with HOME in the sandbox and no database variables set, no `ITIL_USER`, `ITIL_NOW` or `ITIL_UTC`,
    /// and the local zone UTC (a POSIX `TZ`), so the times printed for people do not depend on the machine.
    pub fn itil(&self) -> Command {
        let mut command =
            Command::cargo_bin("itil").expect("the itil binary is built with the cli crate");
        command
            .env("HOME", self.folder.path())
            .env("TZ", "UTC0")
            .env_remove("XDG_DATA_HOME")
            .env_remove("ITIL_DB")
            .env_remove("ITIL_USER")
            .env_remove("ITIL_NOW")
            .env_remove("ITIL_UTC")
            .current_dir(self.folder.path());
        command
    }

    /// A file that is not a SQLite database, so opening it is refused.
    pub fn broken_database(&self) -> PathBuf {
        let path = self.path("broken.db");
        std::fs::write(&path, "this is not a database file at all").expect("the file is written");
        path
    }

    pub fn path(&self, relative: &str) -> PathBuf {
        self.folder.path().join(relative)
    }
}
