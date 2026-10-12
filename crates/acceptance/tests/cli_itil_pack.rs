//! TSK-024 through the binary: the ITIL pack in every new database, `db init`, base traits, the pack end to end.

mod m3_support;

use m3_support::Itil;

const BASE: [&str; 6] = [
    "assignment",
    "prioritization",
    "categorization",
    "service_context",
    "planned_window",
    "resolution",
];

#[test]
fn the_first_command_on_a_new_path_creates_the_database_with_the_pack() {
    let itil = Itil::new();
    assert!(!itil.db.exists());
    let types = itil.ok_json(&["type", "list"]);
    let text = types.to_string();
    for (key, prefix) in [
        ("incident", "INC"),
        ("problem", "PRB"),
        ("change", "CHG"),
        ("service_request", "REQ"),
        ("release", "REL"),
        ("task", "TSK"),
    ] {
        assert!(
            text.contains(key) && text.contains(prefix),
            "{key} {prefix} in {text}"
        );
    }
    let traits = itil.ok_json(&["trait", "list"]);
    for key in BASE {
        let entry = traits["traits"]
            .as_array()
            .unwrap()
            .iter()
            .find(|t| t["key"] == key)
            .unwrap_or_else(|| panic!("{key}"));
        assert_eq!(entry["origin"], "base", "{key}");
    }
}

#[test]
fn base_traits_are_refused_on_edit_and_removal_naming_the_trait() {
    let itil = Itil::with_pack();
    let removal = itil.refused(&["trait", "remove", "resolution", "--yes"]);
    assert!(
        removal.stderr.contains("resolution") && removal.stderr.contains("base"),
        "{}",
        removal.stderr
    );
    let text = "key = \"assignment\"\nname = \"Renamed\"\n[[fields]]\nname = \"assignee\"\nkind = \"user_reference\"\n[[fields]]\nname = \"assignment_group\"\nkind = \"text\"\n";
    let file = itil.file("assignment.toml", text);
    let edit = itil.refused(&["trait", "edit", &file]);
    assert!(
        edit.stderr.contains("assignment") && edit.stderr.contains("base"),
        "{}",
        edit.stderr
    );
}

#[test]
fn db_init_empty_has_nothing_and_both_forms_refuse_an_existing_file() {
    let itil = Itil::empty();
    assert!(itil.ok(&["type", "list"]).stdout.contains("no types"));
    assert!(itil.ok(&["trait", "list"]).stdout.contains("no traits"));
    for arguments in [&["db", "init"][..], &["db", "init", "--empty"][..]] {
        let refused = itil.refused(arguments);
        assert!(refused.stderr.contains("m3.db"), "{}", refused.stderr);
    }
    let with_pack = Itil::with_pack();
    let refused = with_pack.refused(&["db", "init", "--empty"]);
    assert!(refused.stderr.contains("m3.db"), "{}", refused.stderr);
}

#[test]
fn existing_databases_are_left_alone() {
    let empty = Itil::empty();
    empty.ok(&["type", "list"]);
    empty.ok(&["record", "list"]);
    assert!(empty.ok(&["type", "list"]).stdout.contains("no types"));
    assert!(empty.ok(&["trait", "list"]).stdout.contains("no traits"));
    let packed = Itil::with_pack();
    let before = packed.ok(&["--json", "pack", "export", "-"]).stdout;
    packed.ok(&["record", "list"]);
    assert_eq!(packed.ok(&["--json", "pack", "export", "-"]).stdout, before);
}

#[test]
fn an_incident_goes_to_closed_and_a_change_cannot_authorize_without_a_backout_plan() {
    let itil = Itil::with_pack();
    let created = itil
        .ok(&["record", "create", "incident", "--title", "Down"])
        .stdout;
    let key = created.trim();
    assert_eq!(key, "INC-1");
    for state in ["in_progress", "resolved", "closed"] {
        itil.ok(&["record", "move", key, state]);
        assert!(
            itil.ok(&["record", "show", key])
                .stdout
                .contains(&format!("state: {state}"))
        );
    }
    itil.ok(&[
        "record",
        "create",
        "change",
        "--title",
        "Patch",
        "--set",
        "change_type=normal",
    ]);
    itil.ok(&["record", "move", "CHG-1", "assess"]);
    let refused = itil.refused(&["record", "move", "CHG-1", "authorize"]);
    assert!(
        refused.stderr.contains("backout_plan"),
        "{}",
        refused.stderr
    );
    itil.ok(&["record", "set", "CHG-1", "--set", "backout_plan=revert"]);
    itil.ok(&["record", "move", "CHG-1", "authorize"]);
}
