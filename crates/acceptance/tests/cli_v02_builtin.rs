//! REQ-002 built-in traits through the binary: TSK-033, 034, 035, 042, 043, 044.

mod v02_support;

use v02_support::Itil;

#[test]
fn new_databases_have_the_documented_modes_and_schema_5() {
    let pack = Itil::with_pack();
    assert_eq!(
        pack.ok_json(&["builtin", "list"]),
        serde_json::json!({"builtin": {"scope": "off", "assignment": "on", "due": "on"}})
    );
    assert_eq!(pack.ok_json(&["db", "info"])["schema_version"], 5);
    let empty = Itil::empty();
    assert_eq!(
        empty.ok_json(&["builtin", "list"]),
        serde_json::json!({"builtin": {"scope": "off", "assignment": "off", "due": "off"}})
    );
}

#[test]
fn modes_are_kept_and_logged_and_scope_cannot_be_enforced() {
    let itil = Itil::with_pack();
    itil.ok(&["builtin", "set", "scope", "on"]);
    itil.ok(&["builtin", "set", "due", "enforced"]);
    let again = itil.ok(&["builtin", "set", "due", "enforced"]);
    assert!(again.stdout.contains("already"), "{}", again.stdout);
    let list = itil.ok_json(&["builtin", "list"]);
    assert_eq!(list["builtin"]["scope"], "on");
    assert_eq!(list["builtin"]["due"], "enforced");
    let schema_events = itil
        .event_kinds()
        .iter()
        .filter(|k| k.contains("builtin") || k.contains("mode"))
        .count();
    assert!(schema_events >= 2, "{:?}", itil.event_kinds());
    let run = itil.refused(&["builtin", "set", "scope", "enforced"]);
    assert!(run.stderr.contains("scope"), "{}", run.stderr);
}

#[test]
fn values_on_records_show_set_and_are_logged() {
    let itil = Itil::with_pack();
    let key = itil.create(
        "incident",
        "X",
        &[
            "--assignee",
            "adam",
            "--group",
            "dba",
            "--due",
            "2026-11-01T12:00Z",
        ],
    );
    let text = itil.ok(&["record", "show", &key, "--utc"]).stdout;
    for want in [
        "assignee: adam",
        "assignment_group: dba",
        "due: 01.11.2026 12:00 UTC",
    ] {
        assert!(text.contains(want), "{text}");
    }
    let json = itil.ok_json(&["record", "show", &key]);
    assert_eq!(json["record"]["builtin"]["assignee"], "adam");
    assert_eq!(json["record"]["builtin"]["assignment_group"], "dba");
    assert_eq!(json["record"]["builtin"]["due"], "2026-11-01T12:00Z");
    itil.ok(&[
        "record",
        "set",
        &key,
        "--assignee",
        "eve",
        "--group",
        "ops",
        "--due",
        "2027-01-01T00:00Z",
    ]);
    let history = itil.ok(&["record", "history", &key, "--utc"]).stdout;
    for want in [
        "assignee: \"adam\" -> \"eve\"",
        "assignment_group: \"dba\" -> \"ops\"",
        "due: 01.11.2026 12:00 UTC -> 01.01.2027 UTC",
    ] {
        assert!(history.contains(want), "{history}");
    }
    // survives a move
    itil.ok(&["record", "move", &key, "in_progress"]);
    let json = itil.ok_json(&["record", "show", &key]);
    assert_eq!(json["record"]["builtin"]["assignee"], "eve");
}

#[test]
fn a_value_of_an_off_trait_is_refused_naming_it() {
    let itil = Itil::with_pack();
    let run = itil.refused(&[
        "record", "create", "incident", "--title", "X", "--scope", "checkout",
    ]);
    assert!(run.stderr.contains("scope"), "{}", run.stderr);
    itil.ok(&["builtin", "set", "assignment", "off"]);
    let run = itil.refused(&[
        "record",
        "create",
        "incident",
        "--title",
        "X",
        "--assignee",
        "a",
    ]);
    assert!(run.stderr.contains("assign"), "{}", run.stderr);
}

#[test]
fn scopes_are_data_kept_logged_and_checked_on_records() {
    let itil = Itil::with_pack();
    itil.ok(&["scope", "add", "checkout", "--name", "Checkout platform"]);
    let dup = itil.refused(&["scope", "add", "checkout", "--name", "Again"]);
    assert!(dup.stderr.contains("checkout"), "{}", dup.stderr);
    let list = itil.ok_json(&["scope", "list"]);
    assert_eq!(list["scopes"][0]["key"], "checkout");
    assert_eq!(list["scopes"][0]["name"], "Checkout platform");
    assert!(itil.ok(&["scope", "list"]).stdout.contains("checkout"));
    assert!(itil.event_kinds().iter().any(|k| k.contains("scope")));
    itil.ok(&["builtin", "set", "scope", "on"]);
    let run = itil.refused(&[
        "record", "create", "incident", "--title", "X", "--scope", "chekout",
    ]);
    assert!(run.stderr.contains("chekout"), "{}", run.stderr);
    let key = itil.create("incident", "ok", &["--scope", "checkout"]);
    let run = itil.refused(&["record", "set", &key, "--scope", "chekout"]);
    assert!(run.stderr.contains("chekout"), "{}", run.stderr);
    assert_eq!(
        itil.ok_json(&["record", "show", &key])["record"]["builtin"]["scope"],
        "checkout"
    );
}

#[test]
fn users_and_groups_are_data_and_enforced_assignment_checks_them() {
    let itil = Itil::with_pack();
    itil.ok(&["user", "add", "adam", "--name", "Adam K"]);
    itil.ok(&["group", "add", "dba"]);
    itil.ok(&["group", "add-member", "dba", "adam"]);
    assert!(itil.ok(&["user", "list"]).stdout.contains("Adam K"));
    let group = itil.ok_json(&["group", "show", "dba"]);
    assert_eq!(group["members"][0], "adam");
    assert!(itil.ok(&["group", "show", "dba"]).stdout.contains("adam"));
    for args in [
        vec!["user", "add", "adam"],
        vec!["group", "add", "dba"],
        vec!["group", "add-member", "dba", "nobody"],
    ] {
        let run = itil.refused(&args);
        let name = args[args.len() - 1];
        assert!(run.stderr.contains(name), "{args:?}: {}", run.stderr);
    }
    let kinds = itil.event_kinds();
    for want in ["user", "group", "member"] {
        assert!(
            kinds.iter().any(|k| k.contains(want)),
            "{want} in {kinds:?}"
        );
    }
    // assignment on: any text
    itil.ok(&[
        "record",
        "create",
        "incident",
        "--title",
        "free",
        "--assignee",
        "whoever",
    ]);
    itil.ok(&["builtin", "set", "assignment", "enforced"]);
    let run = itil.refused(&[
        "record",
        "create",
        "incident",
        "--title",
        "Y",
        "--assignee",
        "adma",
    ]);
    assert!(run.stderr.contains("adma"), "{}", run.stderr);
    let run = itil.refused(&[
        "record", "create", "incident", "--title", "Y", "--group", "dbx",
    ]);
    assert!(run.stderr.contains("dbx"), "{}", run.stderr);
    itil.ok(&[
        "record",
        "create",
        "incident",
        "--title",
        "Y",
        "--assignee",
        "adam",
        "--group",
        "dba",
    ]);
}
