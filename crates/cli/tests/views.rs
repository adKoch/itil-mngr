//! TSK-038: saved views, managed with `itil view` and run with `record list --view` (REQ-002 §2.6).

mod records_filters_support;

use std::path::PathBuf;

use records_filters_support::Itil;
use tempfile::TempDir;

/// Active or new records with priority 1 or 2, or impact 1; the highest priority first.
const URGENT: &str = r#"
key = "hot"
name = "Urgent"
description = "What needs attention first"

[query]
categories = ["active", "new"]
any_of = [[
    { on = { field = "priority" }, test = { le = 2 } },
    { on = { field = "impact" }, test = { eq = 1 } },
]]
sort = [{ by = { field = "priority" } }]
limit = 20
"#;

const MINE: &str = r#"
key = "my_work"
name = "Mine"
query = { conditions = [{ on = { builtin = "assignee" }, test = "me" }] }
"#;

/// The folder the view files are written in, apart from the database's sandbox.
struct ViewFiles(TempDir);

impl ViewFiles {
    fn new() -> Self {
        ViewFiles(TempDir::new().expect("a temporary folder can be created"))
    }

    fn write(&self, name: &str, text: &str) -> String {
        let path: PathBuf = self.0.path().join(name);
        std::fs::write(&path, text).expect("the view file is written");
        path.display().to_string()
    }
}

fn add(itil: &Itil, files: &ViewFiles, name: &str, text: &str) -> String {
    itil.succeeds(&["view", "add", &files.write(name, text)])
}

#[test]
fn an_added_view_lists_the_records_its_query_matches() {
    let itil = Itil::with_four_records();
    itil.succeeds(&["record", "set", "INC-2", "--set", "impact=1"]);

    add(&itil, &ViewFiles::new(), "urgent.toml", URGENT);

    let listed = itil.keys_listed(&["--view", "hot"]);
    assert_eq!(listed, ["INC-1", "INC-3", "PRB-1", "INC-2"]);
}

#[test]
fn view_list_and_show_print_the_view() {
    let itil = Itil::with_four_records();
    let added = add(&itil, &ViewFiles::new(), "urgent.toml", URGENT);

    let listed = itil.succeeds(&["view", "list"]);
    let shown = itil.succeeds(&["view", "show", "hot"]);

    assert!(added.starts_with("added view hot  Urgent\n"), "{added}");
    assert!(listed.ends_with("\nhot  Urgent\n"), "{listed}");
    assert!(
        shown.starts_with("view hot  Urgent\nWhat needs attention first\nquery: {"),
        "{shown}"
    );
    assert!(shown.contains(r#""limit":20"#), "{shown}");
}

#[test]
fn a_view_comparing_with_me_lists_my_records_once_me_is_set() {
    let itil = Itil::with_four_records();
    add(&itil, &ViewFiles::new(), "mine.toml", MINE);

    let (code, stderr) = itil.refusal(&["record", "list", "--view", "my_work"]);
    itil.succeeds(&["db", "set", "me", "adam"]);

    assert_eq!(code, Some(1));
    assert!(
        stderr.contains("view \"my_work\" compares with me, who is not set"),
        "{stderr}"
    );
    assert!(stderr.contains("itil db set me <user>"), "{stderr}");
    assert_eq!(itil.keys_listed(&["--view", "my_work"]), ["INC-1"]);
}

#[test]
fn a_view_with_an_unknown_field_category_or_key_is_refused_naming_it() {
    let itil = Itil::with_four_records();
    let files = ViewFiles::new();
    let field = MINE.replace("builtin = \"assignee\"", "field = \"colour\"");
    let category = URGENT.replace("\"new\"]", "\"open\"]");
    let key = MINE.replace("name = \"Mine\"", "name = \"Mine\"\nowner = \"adam\"");

    for (name, text, named) in [
        ("f.toml", field, "colour"),
        ("c.toml", category, "open"),
        ("k.toml", key, "owner"),
    ] {
        let (code, stderr) = itil.refusal(&["view", "add", &files.write(name, &text)]);
        assert_eq!(code, Some(1), "{stderr}");
        assert!(stderr.contains(named), "{stderr}");
    }
    let listed = itil.succeeds(&["view", "list"]);
    assert_eq!(
        listed.lines().count(),
        10,
        "only the pack's views: {listed}"
    );
}

#[test]
fn a_removed_view_is_gone() {
    let itil = Itil::with_four_records();
    add(&itil, &ViewFiles::new(), "urgent.toml", URGENT);

    let removed = itil.succeeds(&["view", "remove", "hot"]);

    assert_eq!(removed, "removed view hot  Urgent\n");
    let listed = itil.succeeds(&["view", "list"]);
    assert_eq!(
        listed.lines().count(),
        10,
        "only the pack's views: {listed}"
    );
    let (code, stderr) = itil.refusal(&["record", "list", "--view", "hot"]);
    assert_eq!(code, Some(1));
    assert!(stderr.contains("there is no view \"hot\""), "{stderr}");
}

#[test]
fn a_view_too_large_to_run_is_refused_when_added() {
    let itil = Itil::with_four_records();
    let alternative = r#"{ on = { field = "priority" }, test = "present" }"#;
    let group = vec![alternative; 1100].join(", ");
    let text = format!("key = \"big\"\nname = \"Big\"\nquery = {{ any_of = [[{group}]] }}\n");

    let (code, stderr) = itil.refusal(&["view", "add", &ViewFiles::new().write("big.toml", &text)]);

    assert_eq!(code, Some(1));
    assert!(
        stderr.contains("view \"big\": a query holds at most 100 conditions"),
        "{stderr}"
    );
    let listed = itil.succeeds(&["view", "list"]);
    assert_eq!(
        listed.lines().count(),
        10,
        "only the pack's views: {listed}"
    );
}
