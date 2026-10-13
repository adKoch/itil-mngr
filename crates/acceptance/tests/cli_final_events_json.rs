//! Final testing, REQ-001 §2.6 and §2.8 through the binary: trait and type changes are in the event log, and every
//! command prints JSON (one object on stdout; a refusal one object on stderr).

mod m3_support;

use m3_support::{Itil, VENDOR, WIDGET};
use rusqlite::Connection;

fn kinds(itil: &Itil) -> Vec<String> {
    let connection = Connection::open(&itil.db).unwrap();
    let mut statement = connection
        .prepare("SELECT kind FROM events WHERE record_id IS NULL ORDER BY id")
        .unwrap();
    statement
        .query_map([], |row| row.get::<_, String>(0))
        .unwrap()
        .map(Result::unwrap)
        .collect()
}

#[test]
fn trait_and_type_changes_are_appended_to_the_event_log_in_order() {
    let itil = Itil::empty();
    assert!(kinds(&itil).is_empty());
    let vendor = itil.file("vendor.toml", VENDOR);
    itil.ok(&["trait", "add", &vendor]);
    let edited = format!("{VENDOR}[[fields]]\nname = \"vendor_note\"\nkind = \"text\"\n");
    let edited = itil.file("vendor2.toml", &edited);
    itil.ok(&["trait", "edit", &edited]);
    let widget = itil.file("widget.toml", WIDGET);
    itil.ok(&["type", "add", &widget]);
    itil.ok(&[
        "record",
        "create",
        "widget",
        "--title",
        "w",
        "--set",
        "vendor_name=acme",
    ]);
    itil.ok(&["trait", "remove", "vendor", "--yes"]);
    itil.ok(&["trait", "restore", "vendor", "--yes"]);
    let all = kinds(&itil);
    let schema: Vec<&str> = all.iter().map(String::as_str).collect();
    assert_eq!(
        schema,
        [
            "trait_added",
            "trait_edited",
            "type_added",
            "trait_removed",
            "trait_restored"
        ],
        "{all:?}"
    );
    let history = itil.ok_json(&["record", "history", "WDG-1"]).to_string();
    assert!(history.contains("\"field_changed\""), "{history}");
    assert!(
        history.matches("vendor_name").count() >= 3,
        "set, clear and restore are in the log: {history}"
    );
}

fn object_on_stdout(itil: &Itil, arguments: &[&str]) -> serde_json::Value {
    let mut full = vec!["--json"];
    full.extend_from_slice(arguments);
    let run = itil.run(&full);
    assert_eq!(run.code, 0, "{arguments:?}: {}", run.stderr);
    assert!(run.stderr.is_empty(), "{arguments:?}: {}", run.stderr);
    let value = run.json();
    assert!(value.is_object() || value.is_array(), "{arguments:?}");
    value
}

#[test]
fn every_command_prints_json_and_every_refusal_prints_a_json_error() {
    let itil = Itil::with_pack();
    let vendor = itil.file("vendor.toml", VENDOR);
    let out = itil.folder.path().join("out.toml").display().to_string();
    let ok: Vec<Vec<&str>> = vec![
        vec!["db", "info"],
        vec!["trait", "list"],
        vec!["trait", "show", "prioritization"],
        vec!["trait", "add", &vendor],
        vec!["trait", "edit", &vendor],
        vec!["trait", "remove", "vendor"],
        vec!["trait", "remove", "vendor", "--yes"],
        vec!["trait", "restore", "vendor"],
        vec!["trait", "restore", "vendor", "--yes"],
        vec!["type", "list"],
        vec!["type", "show", "task"],
        vec!["type", "describe", "task"],
        vec!["record", "create", "task", "--title", "a"],
        vec!["record", "create", "task", "--title", "b"],
        vec!["record", "show", "TSK-1"],
        vec!["record", "set", "TSK-1", "--set", "assignment_group=ops"],
        vec!["record", "set", "TSK-1", "--clear", "assignment_group"],
        vec!["record", "move", "TSK-1", "in_progress"],
        vec!["record", "list"],
        vec![
            "record",
            "list",
            "--type",
            "task",
            "--state",
            "open",
            "--trait",
            "prioritization",
        ],
        vec!["record", "history", "TSK-1"],
        vec!["link", "add", "TSK-1", "depends_on", "TSK-2"],
        vec!["link", "list", "TSK-1"],
        vec!["link", "remove", "TSK-1", "depends_on", "TSK-2"],
        vec!["pack", "export", &out],
        vec!["pack", "import", &out],
    ];
    for arguments in &ok {
        object_on_stdout(&itil, arguments);
    }
    let export = itil.run(&["--json", "pack", "export", "-"]);
    assert_eq!(export.code, 0);
    let fresh = Itil::new();
    let init = fresh.run(&["--json", "db", "init", "--empty"]);
    assert_eq!(init.code, 0, "{}", init.stderr);
    init.json();
    let again = fresh.run(&["--json", "db", "init"]);
    assert_eq!(again.code, 1);

    let refused: Vec<Vec<&str>> = vec![
        vec!["trait", "show", "nope"],
        vec!["trait", "remove", "prioritization", "--yes"],
        vec!["trait", "restore", "prioritization"],
        vec!["type", "show", "nope"],
        vec!["type", "describe", "nope"],
        vec!["record", "create", "nope", "--title", "x"],
        vec!["record", "create", "task", "--title", " "],
        vec!["record", "show", "TSK-99"],
        vec!["record", "set", "TSK-1", "--set", "nope=1"],
        vec!["record", "move", "TSK-1", "nope"],
        vec!["record", "list", "--type", "nope"],
        vec!["record", "history", "TSK-99"],
        vec!["link", "add", "TSK-1", "nope", "TSK-2"],
        vec!["link", "list", "TSK-99"],
        vec!["link", "remove", "TSK-1", "depends_on", "TSK-2"],
        vec!["pack", "import", "/nonexistent/file.toml"],
    ];
    for arguments in &refused {
        let mut full = vec!["--json"];
        full.extend_from_slice(arguments);
        let run = itil.run(&full);
        assert_eq!(run.code, 1, "{arguments:?}: {}", run.stdout);
        assert!(run.stdout.is_empty(), "{arguments:?}: {}", run.stdout);
        let error = run.error_json();
        assert!(error["error"].is_string(), "{arguments:?}");
        assert!(
            error["problems"].as_array().is_some_and(|p| !p.is_empty()),
            "{arguments:?}"
        );
    }
}
