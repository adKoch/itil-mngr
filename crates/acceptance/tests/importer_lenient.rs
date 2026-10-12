//! TSK-028: the `markdown-records` importer reads loose front-matter lines, falls back for a title and turns a
//! status into a state; built and run as a process on a temporary database.

mod m3_support;

use std::path::{Path, PathBuf};
use std::process::Command;

use m3_support::Itil;

const MAPPING: &str = r##"
title_fallback = "heading"
description_from_body = true

[[types]]
id_prefix = "TSK-"
type = "task"
states = { completed = "done", working = "in_progress", open = "open" }
"##;

fn importer() -> PathBuf {
    let manifest =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../importers/markdown-records/Cargo.toml");
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".into());
    let status = Command::new(cargo)
        .args(["build", "--locked", "--quiet", "--manifest-path"])
        .arg(&manifest)
        .status()
        .unwrap();
    assert!(status.success());
    manifest
        .parent()
        .unwrap()
        .join("target/debug/markdown-records")
}

struct Case {
    itil: Itil,
    notes: PathBuf,
    mapping: String,
}

impl Case {
    fn new(mapping: &str) -> Self {
        let itil = Itil::with_pack();
        let notes = itil.folder.path().join("notes");
        std::fs::create_dir(&notes).unwrap();
        let mapping = itil.file("map.toml", mapping);
        Case {
            itil,
            notes,
            mapping,
        }
    }
    fn write(&self, name: &str, text: &str) {
        std::fs::write(self.notes.join(name), text).unwrap();
    }
    fn run(&self) -> (i32, String, String) {
        let out = Command::new(importer())
            .arg(&self.notes)
            .args(["--mapping", &self.mapping, "--itil"])
            .arg(assert_cmd::cargo::cargo_bin("itil"))
            .arg("--db")
            .arg(&self.itil.db)
            .env("HOME", self.itil.folder.path())
            .env_remove("ITIL_DB")
            .output()
            .unwrap();
        (
            out.status.code().unwrap(),
            String::from_utf8_lossy(&out.stdout).into_owned(),
            String::from_utf8_lossy(&out.stderr).into_owned(),
        )
    }
    fn record(&self, key: &str) -> serde_json::Value {
        self.itil.ok_json(&["record", "show", key])["record"].clone()
    }
}

#[test]
fn a_front_matter_line_that_is_not_yaml_is_read_as_text_and_named() {
    let case = Case::new(MAPPING);
    case.write(
        "TSK-1.md",
        "---\nid: TSK-1\ntitle: Loose\nrequirement: REQ-001 (rules: REQ-001-A §1–§4)\n---\nbody\n",
    );
    let (code, out, err) = case.run();
    assert_eq!(code, 0, "{out} {err}");
    assert!(out.contains("TSK-1"), "{out}");
    assert!(
        {
            let all = out.clone() + &err;
            all.contains("TSK-1.md: line 4")
        },
        "the line read this way is named: {out} {err}"
    );
    assert_eq!(case.record("TSK-1")["title"], "Loose");
}

#[test]
fn a_title_comes_from_the_first_heading_and_without_a_fallback_the_file_is_refused() {
    let case = Case::new(MAPPING);
    case.write(
        "TSK-2.md",
        "---\nid: TSK-2\n---\n```\n# not a heading\n```\n# Real heading\ntext\n",
    );
    let (code, out, err) = case.run();
    assert_eq!(code, 0, "{out} {err}");
    assert_eq!(case.record("TSK-1")["title"], "Real heading");

    let by_id = Case::new(&MAPPING.replace("heading", "id"));
    by_id.write("TSK-5.md", "---\nid: TSK-5\n---\ntext\n");
    assert_eq!(by_id.run().0, 0);
    assert_eq!(by_id.record("TSK-1")["title"], "TSK-5");

    let none = Case::new(&MAPPING.replace("title_fallback = \"heading\"", ""));
    none.write("TSK-3.md", "---\nid: TSK-3\n---\n# Heading\n");
    let (code, _, err) = none.run();
    assert_eq!(code, 1, "{err}");
    assert!(err.contains("TSK-3.md") && err.contains("title"), "{err}");
    assert!(
        none.itil
            .ok_json(&["record", "list"])
            .as_array()
            .unwrap()
            .is_empty()
    );
}

#[test]
fn a_status_moves_the_record_through_the_workflow_and_a_bad_one_is_reported() {
    let case = Case::new(MAPPING);
    case.write(
        "TSK-1.md",
        "---\nid: TSK-1\ntitle: Done\nstatus: completed\n---\n",
    );
    case.write(
        "TSK-2.md",
        "---\nid: TSK-2\ntitle: Odd\nstatus: whatever\n---\n",
    );
    case.write(
        "TSK-3.md",
        "---\nid: TSK-3\ntitle: Working\nstatus: working\n---\n",
    );
    let (code, out, err) = case.run();
    assert_eq!(code, 1, "{out} {err}");
    assert!(
        err.contains("TSK-2.md") && err.contains("whatever"),
        "{err}"
    );
    assert_eq!(case.record("TSK-1")["state"], "done");
    assert_eq!(case.record("TSK-2")["state"], "open");
    assert_eq!(case.record("TSK-3")["state"], "in_progress");
    let history = case.itil.ok(&["record", "history", "TSK-1"]).stdout;
    assert!(
        history.contains("moved open -> in_progress")
            && history.contains("moved in_progress -> done"),
        "{history}"
    );
}

#[test]
fn a_state_the_workflow_lacks_is_reported_and_a_second_run_adds_nothing() {
    let mapping = MAPPING.replace("open = \"open\"", "open = \"open\", nowhere = \"flying\"");
    let case = Case::new(&mapping);
    case.write(
        "TSK-1.md",
        "---\nid: TSK-1\ntitle: A\nstatus: completed\n---\n",
    );
    case.write(
        "TSK-2.md",
        "---\nid: TSK-2\ntitle: B\nstatus: nowhere\n---\n",
    );
    let (code, _, err) = case.run();
    assert_eq!(code, 1);
    assert!(err.contains("TSK-2.md") && err.contains("flying"), "{err}");
    assert_eq!(case.record("TSK-2")["state"], "open");
    let before = case.itil.ok(&["--json", "record", "list"]).stdout;
    let (_, out, _) = case.run();
    assert_eq!(out.matches("already imported").count(), 2, "{out}");
    assert!(!out.contains("created"));
    assert_eq!(case.itil.ok(&["--json", "record", "list"]).stdout, before);
}
