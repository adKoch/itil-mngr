//! Helper for the M3 binary tests: `itil` on a database file of its own, created as the test says (with the ITIL
//! pack by default, empty with `init_empty`), HOME in a temporary folder so the default database is never reached.
#![allow(dead_code)]

use std::path::PathBuf;

use assert_cmd::Command;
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
    pub fn error_json(&self) -> Value {
        serde_json::from_str(&self.stderr).expect("stderr is one JSON value")
    }
}

pub struct Itil {
    pub folder: TempDir,
    pub db: PathBuf,
}

impl Itil {
    /// A folder with no database file yet.
    pub fn new() -> Self {
        let folder = TempDir::new().unwrap();
        let db = folder.path().join("m3.db");
        Itil { folder, db }
    }

    /// A database with the ITIL pack, made by the first command.
    pub fn with_pack() -> Self {
        let itil = Self::new();
        itil.ok(&["db", "init"]);
        itil
    }

    pub fn empty() -> Self {
        let itil = Self::new();
        itil.ok(&["db", "init", "--empty"]);
        itil
    }

    pub fn file(&self, name: &str, text: &str) -> String {
        let path = self.folder.path().join(name);
        std::fs::write(&path, text).unwrap();
        path.display().to_string()
    }

    pub fn run(&self, arguments: &[&str]) -> Run {
        let output = Command::cargo_bin("itil")
            .expect("the itil binary is built")
            .env("HOME", self.folder.path())
            .env_remove("XDG_DATA_HOME")
            .env_remove("ITIL_DB")
            .current_dir(self.folder.path())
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

    pub fn ok_json(&self, arguments: &[&str]) -> Value {
        let mut all = vec!["--json"];
        all.extend_from_slice(arguments);
        self.ok(&all).json()
    }

    /// Exit code 1 and nothing on stdout.
    pub fn refused(&self, arguments: &[&str]) -> Run {
        let run = self.run(arguments);
        assert_eq!(
            run.code, 1,
            "{arguments:?}: out {} err {}",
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

pub const VENDOR: &str =
    "key = \"vendor\"\nname = \"Vendor\"\n[[fields]]\nname = \"vendor_name\"\nkind = \"text\"\n";

pub const WIDGET: &str = r#"
key = "widget"
name = "Widget"
prefix = "WDG"
trait_keys = ["vendor"]
[workflow]
states = ["new", "done"]
transitions = [{ from = "new", to = "done" }]
[required_on]
done = ["vendor_name"]
"#;

/// An empty database with the custom trait "vendor" and the type "widget" using it.
pub fn with_widget() -> Itil {
    let itil = Itil::empty();
    let vendor = itil.file("vendor.toml", VENDOR);
    itil.ok(&["trait", "add", &vendor]);
    let widget = itil.file("widget.toml", WIDGET);
    itil.ok(&["type", "add", &widget]);
    itil
}
