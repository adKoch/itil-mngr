//! Runs the importer and the built `itil` against a database of its own in a temporary folder.
//!
//! The `itil` binary is named by `ITIL_BIN`; the `test` check group builds it and sets it
//! (`scripts/lib/groups.sh`), so these tests use no crate of the tool.

// Each test file uses a part of the support, so the rest is unused in that file.
#![allow(dead_code)]

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use assert_cmd::cargo::CommandCargoExt;
use serde_json::Value;
use tempfile::TempDir;

pub struct Sandbox {
    folder: TempDir,
    pub database: PathBuf,
}

impl Sandbox {
    pub fn new() -> Self {
        let folder = tempfile::tempdir().expect("a temporary folder");
        let database = folder.path().join("itil.db");
        Self { folder, database }
    }

    pub fn path(&self) -> &Path {
        self.folder.path()
    }

    /// Imports a folder of the samples with the samples' mapping.
    pub fn import_samples(&self, samples_folder: &str) -> Imported {
        self.import(&samples().join(samples_folder))
    }

    pub fn import(&self, folder: &Path) -> Imported {
        self.import_with_mapping(folder, &samples().join("mapping.toml"))
    }

    pub fn import_with_mapping(&self, folder: &Path, mapping: &Path) -> Imported {
        let output = Command::cargo_bin("markdown-records")
            .expect("the importer is built")
            .arg(folder)
            .arg("--mapping")
            .arg(mapping)
            .arg("--db")
            .arg(&self.database)
            .arg("--itil")
            .arg(itil_binary())
            .output()
            .expect("the importer runs");
        Imported::from(output)
    }

    /// The `--json` answer of an itil command that must succeed.
    pub fn itil(&self, arguments: &[&str]) -> Value {
        let output = Command::new(itil_binary())
            .arg("--json")
            .arg("--db")
            .arg(&self.database)
            .args(arguments)
            .output()
            .expect("itil runs");
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(
            output.status.success(),
            "itil {arguments:?} failed: {stderr}"
        );
        serde_json::from_slice(&output.stdout).expect("itil prints JSON")
    }

    /// `(kind, key)` of every link the record starts, sorted.
    pub fn outgoing_links(&self, key: &str) -> Vec<(String, String)> {
        let list = self.itil(&["link", "list", key]);
        let mut links: Vec<_> = list["outgoing"]
            .as_array()
            .expect("outgoing links")
            .iter()
            .map(|link| (text(&link["kind"]), text(&link["key"])))
            .collect();
        links.sort();
        links
    }
}

pub struct Imported {
    pub code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
}

impl From<Output> for Imported {
    fn from(output: Output) -> Self {
        Self {
            code: output.status.code(),
            stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
        }
    }
}

impl Imported {
    /// The stdout line about the file whose name starts with `file_prefix`.
    pub fn line_of(&self, file_prefix: &str) -> &str {
        let marker = format!("/{file_prefix}");
        self.stdout
            .lines()
            .find(|line| line.contains(&marker))
            .unwrap_or_else(|| panic!("no line for {file_prefix} in:\n{}", self.stdout))
    }
}

pub fn samples() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("samples")
}

pub fn text(value: &Value) -> String {
    value.as_str().expect("a JSON text").to_owned()
}

fn itil_binary() -> PathBuf {
    let path = std::env::var_os("ITIL_BIN")
        .expect("ITIL_BIN names the built itil binary; scripts/test.sh builds it and sets it");
    PathBuf::from(path)
}
