//! TSK-023 and TSK-027: the `markdown-records` importer as a process, on generated Markdown files, running the built
//! `itil` against a temporary database. The importer is a Cargo project of its own, so the test builds it first with
//! `cargo build --manifest-path` (the same build the importer's own checks use).

mod m3_support;

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

use m3_support::Itil;

fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap()
}

fn importer_binary() -> &'static PathBuf {
    static BINARY: OnceLock<PathBuf> = OnceLock::new();
    BINARY.get_or_init(|| {
        let manifest = repository().join("importers/markdown-records/Cargo.toml");
        let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".into());
        let status = Command::new(cargo)
            .args(["build", "--locked", "--quiet", "--manifest-path"])
            .arg(&manifest)
            .status()
            .unwrap();
        assert!(status.success(), "the importer builds");
        manifest
            .parent()
            .unwrap()
            .join("target/debug/markdown-records")
    })
}

fn itil_binary() -> PathBuf {
    assert_cmd::cargo::cargo_bin("itil")
}

const MAPPING: &str = r#"
description_from_body = true

[[types]]
id_prefix = "INC-"
type = "incident"
fields = { impact = "impact", team = "assignment_group" }

[[types]]
id_prefix = "CHG-"
type = "change"
fields = { kind = "change_type" }

[links]
resolves = "resolves"
depends_on = "depends_on"
"#;

struct Import {
    code: i32,
    stdout: String,
    stderr: String,
}

struct Case {
    itil: Itil,
    notes: PathBuf,
}

impl Case {
    fn new() -> Self {
        let itil = Itil::with_pack();
        let notes = itil.folder.path().join("notes");
        std::fs::create_dir(&notes).unwrap();
        Case { itil, notes }
    }

    fn write(&self, name: &str, text: &str) -> String {
        let path = self.notes.join(name);
        std::fs::write(&path, text).unwrap();
        path.display().to_string()
    }

    fn run(&self) -> Import {
        let mapping = self.itil.file("mapping.toml", MAPPING);
        let output = Command::new(importer_binary())
            .arg(&self.notes)
            .args(["--mapping", &mapping, "--itil"])
            .arg(itil_binary())
            .arg("--db")
            .arg(&self.itil.db)
            .env("HOME", self.itil.folder.path())
            .env_remove("ITIL_DB")
            .output()
            .unwrap();
        Import {
            code: output.status.code().unwrap(),
            stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
        }
    }

    fn records(&self) -> Vec<serde_json::Value> {
        self.itil
            .ok_json(&["record", "list"])
            .as_array()
            .unwrap()
            .clone()
    }

    fn snapshot(&self) -> String {
        self.itil.ok(&["--json", "pack", "export", "-"]).stdout
            + &serde_json::to_string(&self.records()).unwrap()
    }
}

fn note(id: &str, title: &str, extra: &str, body: &str) -> String {
    format!("---\nid: {id}\ntitle: {title}\n{extra}---\n{body}\n")
}

#[test]
fn files_become_records_with_fields_and_links_and_their_keys_are_printed() {
    let case = Case::new();
    case.write(
        "a.md",
        &note(
            "INC-7",
            "Site down",
            "impact: 2\nteam: ops\n",
            "It is down.",
        ),
    );
    case.write(
        "b.md",
        &note(
            "CHG-3",
            "Fix it",
            "kind: normal\nresolves: INC-7\n",
            "Patch.",
        ),
    );
    case.write("c.md", "no front matter here\n");
    let run = case.run();
    assert_eq!(run.code, 0, "{} {}", run.stdout, run.stderr);
    let records = case.records();
    assert_eq!(records.len(), 2);
    let incident = records.iter().find(|r| r["type"] == "incident").unwrap();
    assert_eq!(incident["title"], "Site down");
    assert_eq!(incident["fields"]["impact"], 2);
    assert_eq!(incident["builtin"]["assignment_group"], "ops");
    assert_eq!(
        incident["description"].as_str().unwrap().trim(),
        "It is down."
    );
    for key in ["INC-1", "CHG-1"] {
        assert!(run.stdout.contains(key), "{key}: {}", run.stdout);
    }
    let links = case.itil.ok(&["link", "list", "CHG-1"]).stdout;
    assert!(
        links.contains("resolves") && links.contains("INC-1"),
        "{links}"
    );
}

#[test]
fn a_second_run_reports_already_imported_and_changes_nothing() {
    let case = Case::new();
    case.write("a.md", &note("INC-7", "Site down", "", "x"));
    case.write(
        "b.md",
        &note("CHG-3", "Fix it", "kind: normal\nresolves: INC-7\n", "y"),
    );
    assert_eq!(case.run().code, 0);
    let before = case.snapshot();
    let again = case.run();
    assert_eq!(again.code, 0, "{}", again.stderr);
    assert_eq!(
        again.stdout.matches("already imported").count(),
        2,
        "{}",
        again.stdout
    );
    assert!(!again.stdout.contains("created"));
    assert_eq!(case.snapshot(), before);
}

#[test]
fn a_refused_file_is_reported_with_its_path_and_the_others_are_imported() {
    let case = Case::new();
    let bad = case.write("bad.md", &note("INC-1", "Bad", "impact: 99\n", "x"));
    case.write("good.md", &note("INC-2", "Good", "impact: 2\n", "x"));
    let run = case.run();
    assert_eq!(run.code, 1);
    assert!(
        run.stderr.contains(&bad) && run.stderr.contains("impact"),
        "{}",
        run.stderr
    );
    let records = case.records();
    assert_eq!(records.len(), 1);
    assert_eq!(records[0]["title"], "Good");
}

#[test]
fn a_body_over_128_kib_is_reported_for_that_file_only() {
    let case = Case::new();
    let huge = case.write(
        "huge.md",
        &note("INC-1", "Huge", "", &"x".repeat(200 * 1024)),
    );
    case.write("fine.md", &note("INC-2", "Fine", "", "small"));
    let run = case.run();
    assert_eq!(run.code, 1, "{} {}", run.stdout, run.stderr);
    assert!(run.stderr.contains(&huge), "{}", run.stderr);
    assert!(
        run.stderr.to_lowercase().contains("description") || run.stderr.contains("bytes"),
        "{}",
        run.stderr
    );
    let titles: Vec<String> = case
        .records()
        .iter()
        .map(|r| r["title"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(titles, ["Fine"]);
}

#[test]
fn an_empty_title_in_a_file_is_refused_and_the_others_go_in() {
    let case = Case::new();
    let empty = case.write("empty.md", "---\nid: INC-1\ntitle: \"\"\n---\nbody\n");
    case.write("fine.md", &note("INC-2", "Fine", "", "small"));
    let run = case.run();
    assert_eq!(run.code, 1, "{} {}", run.stdout, run.stderr);
    assert!(
        run.stderr.contains(&empty) && run.stderr.contains("title"),
        "{}",
        run.stderr
    );
    assert_eq!(case.records().len(), 1);
}

#[test]
fn the_importer_is_coupled_to_the_tool_only_through_the_itil_command() {
    let folder = repository().join("importers/markdown-records");
    let manifest = std::fs::read_to_string(folder.join("Cargo.toml")).unwrap();
    assert!(
        !manifest.contains("path ="),
        "no path dependency on the tool's crates"
    );
    for name in ["kernel", "storage", "cli"] {
        assert!(!manifest.contains(&format!("{name} =")), "{name}");
    }
    assert!(manifest.contains("[workspace]"), "its own workspace root");
    let root = std::fs::read_to_string(repository().join("Cargo.toml")).unwrap();
    assert!(
        !root.contains("importers"),
        "not a member of the tool's workspace"
    );
    assert!(
        folder.join("samples").is_dir(),
        "its sample records are in its own folder"
    );
}
