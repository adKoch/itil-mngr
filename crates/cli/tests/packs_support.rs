//! Shared by the `itil pack` binary tests: a source database holding the ITIL pack and a custom trait, its
//! export, and empty databases to import into.

#![allow(dead_code)] // each test file uses a part of it

#[path = "support/mod.rs"]
mod support;

use std::path::{Path, PathBuf};
use std::process::Output;

use serde_json::Value;
use support::Sandbox;

pub const CUSTOM_TRAIT: &str = r#"
key = "vendor"
name = "Vendor"

[[fields]]
name = "vendor_name"
kind = "text"
"#;

/// The source database's name in the sandbox.
pub const SOURCE: &str = "source.db";

/// Runs `itil` in a sandbox, each call against the database it is given.
pub struct Itil {
    pub sandbox: Sandbox,
}

impl Itil {
    pub fn in_sandbox() -> Self {
        Self {
            sandbox: Sandbox::new(),
        }
    }

    pub fn path(&self, name: &str) -> PathBuf {
        self.sandbox.path(name)
    }

    pub fn run(&self, database: &Path, arguments: &[&str]) -> Output {
        let mut command = self.sandbox.itil();
        command.arg("--db").arg(database).args(arguments);
        command.output().expect("the binary runs")
    }

    pub fn succeed(&self, database: &Path, arguments: &[&str]) -> Output {
        let output = self.run(database, arguments);
        assert!(output.status.success(), "{arguments:?}: {output:?}");
        output
    }

    pub fn json(&self, database: &Path, arguments: &[&str]) -> Value {
        let output = self.succeed(database, &[&["--json"], arguments].concat());
        serde_json::from_slice(&output.stdout).expect("stdout is one JSON object")
    }

    /// `trait list` and `type list` in JSON.
    pub fn definitions(&self, database: &Path) -> (Value, Value) {
        let traits = self.json(database, &["trait", "list"]);
        (traits, self.json(database, &["type", "list"]))
    }

    pub fn write(&self, name: &str, text: &str) -> PathBuf {
        let path = self.path(name);
        std::fs::write(&path, text).expect("the file is written");
        path
    }

    /// The ITIL pack plus the custom trait "vendor".
    pub fn source_database(&self) -> PathBuf {
        let database = self.path(SOURCE);
        self.succeed(&database, &["db", "init"]);
        let trait_file = self.write("vendor.toml", CUSTOM_TRAIT);
        self.succeed(&database, &["trait", "add", text(&trait_file)]);
        database
    }

    /// The source database exported to `setup.toml`.
    pub fn exported_file(&self) -> PathBuf {
        let file = self.path("setup.toml");
        let source = self.source_database();
        self.succeed(&source, &["pack", "export", text(&file)]);
        file
    }

    pub fn empty_database(&self, name: &str) -> PathBuf {
        let database = self.path(name);
        self.succeed(&database, &["db", "init", "--empty"]);
        database
    }
}

pub fn text(path: &Path) -> &str {
    path.to_str().expect("sandbox paths are UTF-8")
}
