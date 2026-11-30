//! 0.3.1 (REQ-004): CHANGELOG.md read from outside, and the release-notes helper the release script uses.

use std::path::{Path, PathBuf};
use std::process::Command;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn changelog() -> String {
    std::fs::read_to_string(root().join("CHANGELOG.md")).unwrap()
}

fn notes_tool(args: &[&str]) -> (bool, String, String) {
    let out = Command::new("python3")
        .arg(root().join("scripts/lib/release_notes.py"))
        .args(args)
        .output()
        .unwrap();
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).to_string(),
        String::from_utf8_lossy(&out.stderr).to_string(),
    )
}

/// The body of "## [version] - ..." found line by line, up to the next "## " heading or link reference.
fn section_body(text: &str, version: &str) -> String {
    let mut lines = text.lines();
    let prefix = format!("## [{version}] - ");
    lines.find(|l| l.starts_with(&prefix)).unwrap();
    let body: Vec<&str> = lines
        .take_while(|l| !l.starts_with("## ") && !l.starts_with("[0."))
        .collect();
    body.join("\n").trim_matches('\n').to_string() + "\n"
}

#[test]
fn one_section_per_version_newest_first() {
    let text = changelog();
    // later versions (0.3.1 at its RC) add sections above these three
    let headings: Vec<&str> = text.lines().filter(|l| l.starts_with("## [")).collect();
    assert_eq!(
        headings[headings.len() - 3..],
        [
            "## [0.3.0] - 2026-11-19",
            "## [0.2.0] - 2026-11-18",
            "## [0.1.0] - 2026-10-12"
        ]
    );
}

#[test]
fn each_section_ends_with_its_decisions() {
    let text = changelog();
    for version in ["0.3.0", "0.2.0", "0.1.0"] {
        let body = section_body(&text, version);
        let last_heading = body.lines().rev().find(|l| l.starts_with("### ")).unwrap();
        assert_eq!(last_heading, "### Decisions and trade-offs", "{version}");
        assert!(body.contains("### Added"), "{version}");
        let after: Vec<&str> = body.lines().skip_while(|l| *l != last_heading).collect();
        assert!(after.len() >= 3, "{version}: decisions have entries");
    }
}

#[test]
fn notes_are_exactly_the_section_body_for_every_version() {
    let path = root().join("CHANGELOG.md");
    for version in ["0.3.0", "0.2.0", "0.1.0"] {
        let (ok, out, err) = notes_tool(&["notes", path.to_str().unwrap(), version]);
        assert!(ok, "{version}: {err}");
        assert_eq!(out, section_body(&changelog(), version), "{version}");
        assert!(!out.contains("## ["), "no heading in the notes");
    }
}

#[test]
fn a_version_without_a_section_is_refused_with_the_reason() {
    let path = root().join("CHANGELOG.md");
    let (ok, out, err) = notes_tool(&["notes", path.to_str().unwrap(), "9.9.9"]);
    assert!(!ok);
    assert!(out.is_empty());
    assert!(err.contains("9.9.9"), "{err}");
}

#[test]
fn candidates_name_their_version_and_use_the_base_section() {
    let (ok, out, _) = notes_tool(&["version", "v0.3.1-rc.1"]);
    assert!(ok);
    assert_eq!(out.trim(), "0.3.1-rc.1 0.3.1 yes");
    let (ok, out, _) = notes_tool(&["version", "v0.3.1"]);
    assert!(ok);
    assert_eq!(out.trim(), "0.3.1 0.3.1 no");
    let (ok, _, err) = notes_tool(&["version", "0.3.1"]);
    assert!(!ok);
    assert!(!err.is_empty());
}

#[test]
fn latest_is_only_the_highest_release_never_a_candidate() {
    let tags = ["v0.3.0", "v0.10.0", "v0.2.0", "v0.11.0-rc.1"];
    let latest = |tag: &str| {
        let mut args = vec!["latest", tag];
        args.extend(tags);
        notes_tool(&args).1.trim().to_string()
    };
    assert_eq!(latest("v0.10.0"), "yes");
    assert_eq!(latest("v0.3.0"), "no", "0.10 is higher than 0.3");
    assert_eq!(latest("v0.2.0"), "no");
    assert_eq!(latest("v0.11.0-rc.1"), "no");
}
