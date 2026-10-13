//! Final testing 0.2: TSK-048 (one copy of the view failure mapping, the list row and the set-me hint),
//! seen from outside across the commands that share them.
mod v02_support;
use v02_support::Itil;

fn hint_lines(text: &str) -> Vec<String> {
    text.lines()
        .filter(|l| l.contains("db set me"))
        .map(|l| l.trim().to_string())
        .collect()
}

#[test]
fn the_set_me_hint_reads_the_same_in_db_info_list_view_and_status() {
    let itil = Itil::with_pack();
    let from_list = itil.refused(&["record", "list", "--view", "mine"]);
    let from_status = itil.ok(&["status"]);
    let from_info = itil.ok(&["db", "info"]);
    let list_hint = hint_lines(&from_list.stderr);
    let status_hint = hint_lines(&from_status.stdout);
    let info_hint = hint_lines(&from_info.stdout);
    assert!(!list_hint.is_empty(), "{}", from_list.stderr);
    assert!(!status_hint.is_empty(), "{}", from_status.stdout);
    assert!(!info_hint.is_empty(), "{}", from_info.stdout);
    // the sentence that tells how to set me is the same everywhere it appears
    let sentence = |lines: &[String]| {
        let l = &lines[0];
        l[l.find("ITIL_USER").unwrap_or(0)..].to_string()
    };
    let s = sentence(&list_hint);
    assert!(
        sentence(&status_hint).contains(s.trim_end_matches('.')),
        "{s} vs {status_hint:?}"
    );
    assert!(
        sentence(&info_hint).contains(s.trim_end_matches('.')),
        "{s} vs {info_hint:?}"
    );
}

#[test]
fn status_rows_are_the_rows_of_record_list_view() {
    let itil = Itil::with_pack();
    itil.create("incident", "db down", &["--set", "priority=1"]);
    itil.create(
        "incident",
        "slow page",
        &["--set", "priority=2", "--assignee", "adam"],
    );
    itil.create("incident", "minor", &["--set", "priority=4"]);
    let list = itil
        .ok_as("adam", &["record", "list", "--view", "urgent"])
        .stdout;
    let status = itil.ok_as("adam", &["status"]).stdout;
    assert!(!list.trim().is_empty());
    for row in list.lines().filter(|l| !l.trim().is_empty()) {
        assert!(
            status.contains(row),
            "row {row:?} of record list missing from status:\n{status}"
        );
    }
    assert!(!list.contains("minor"));
}

#[test]
fn a_pack_view_with_a_bad_key_is_refused_naming_it_once_and_nothing_is_written() {
    let target = Itil::empty();
    let file = target.file(
        "bad.toml",
        "[[views]]\nkey = \"Bad Key\"\nname = \"B\"\n[views.query]\ncategories = [\"new\"]\n",
    );
    let run = target.refused(&["pack", "import", &file]);
    assert_eq!(run.stderr.matches("Bad Key").count(), 1, "{}", run.stderr);
    assert!(
        target.ok_json(&["view", "list"])["views"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    // `view add` of the same content refuses with the same key naming
    let single = target.file(
        "single.toml",
        "key = \"Bad Key\"\nname = \"B\"\n[query]\ncategories = [\"new\"]\n",
    );
    let add = target.refused(&["view", "add", &single]);
    assert_eq!(add.stderr.matches("Bad Key").count(), 1, "{}", add.stderr);
}
