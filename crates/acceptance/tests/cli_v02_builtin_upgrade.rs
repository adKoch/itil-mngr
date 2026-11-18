//! REQ-002 me and the 0.1 upgrade through the binary: TSK-035, 042, 044.

mod v02_support;

use v02_support::Itil;

#[test]
fn me_comes_from_the_environment_or_the_database() {
    let itil = Itil::with_pack();
    let none = itil.ok(&["db", "info"]).stdout;
    assert!(
        none.contains("me: not set") && none.contains("ITIL_USER"),
        "{none}"
    );
    let env = itil.run_as(Some("adam"), &["db", "info"]).stdout;
    assert!(env.contains("me: adam"), "{env}");
    let json = itil.run_as(Some("adam"), &["--json", "db", "info"]).json();
    assert_eq!(json["me"], "adam");
    itil.ok(&["db", "set", "me", "bob"]);
    assert!(itil.ok(&["db", "info"]).stdout.contains("me: bob"));
    assert!(
        itil.run_as(Some("eve"), &["db", "info"])
            .stdout
            .contains("me: eve")
    );
    assert_eq!(itil.ok_json(&["db", "info"])["me"], "bob");
}

#[test]
fn a_v01_database_is_migrated_and_reads_as_before() {
    let itil = Itil::from_v01();
    assert_eq!(itil.ok_json(&["db", "info"])["schema_version"], 5);
    assert_eq!(
        itil.ok_json(&["builtin", "list"]),
        serde_json::json!({"builtin": {"scope": "off", "assignment": "off", "due": "off"}})
    );
    let show = itil.ok(&["record", "show", "INC-1"]).stdout;
    assert!(
        show.contains("assignee: \"adam\"") && show.contains("priority: 2"),
        "{show}"
    );
    assert_eq!(itil.keys(&["--type", "incident"]), ["INC-1", "INC-2"]);
    // its types load with a category per state, derived
    let ty = itil.ok_json(&["type", "show", "incident"]);
    let categories = &ty["workflow"]["categories"];
    assert!(
        categories.is_object() && categories.as_object().unwrap().len() >= 2,
        "{ty}"
    );
    assert_eq!(categories["new"], "new");
    assert_eq!(categories["closed"], "done");
    assert_eq!(categories["cancelled"], "cancelled");
}

#[test]
fn turning_assignment_on_moves_the_old_values_in_one_step() {
    let itil = Itil::from_v01();
    itil.ok(&["builtin", "set", "assignment", "on"]);
    let json = itil.ok_json(&["record", "show", "INC-1"]);
    assert_eq!(json["record"]["builtin"]["assignee"], "adam");
    assert_eq!(json["record"]["builtin"]["assignment_group"], "dba");
    assert!(json["record"]["fields"].get("assignee").is_none(), "{json}");
    assert_eq!(itil.keys(&["--assignee", "adam"]), ["INC-1"]);
    assert_eq!(itil.keys(&["--assignee", "bob"]), ["CHG-1"]);
    let ty = itil.ok(&["type", "show", "incident"]).stdout;
    assert!(!ty.contains("  assignment\n"), "{ty}");
    let traits = itil.ok(&["trait", "list"]).stdout;
    assert!(!traits.contains("assignment"), "{traits}");
    let history = itil.ok(&["record", "history", "INC-1"]).stdout;
    assert!(
        history.contains("assignee: (none) -> \"adam\"")
            && history.contains("the trait assignment was removed"),
        "{history}"
    );
}

#[test]
fn a_refused_move_changes_nothing_and_names_the_values() {
    let itil = Itil::from_v01();
    itil.ok(&["user", "add", "adam"]);
    itil.ok(&["group", "add", "dba"]);
    let before = itil.ok(&["record", "show", "CHG-1"]).stdout;
    let run = itil.refused(&["builtin", "set", "assignment", "enforced"]);
    assert!(
        run.stderr.contains("CHG-1") && run.stderr.contains("bob"),
        "{}",
        run.stderr
    );
    assert_eq!(
        itil.ok_json(&["builtin", "list"])["builtin"]["assignment"],
        "off"
    );
    assert_eq!(itil.ok(&["record", "show", "CHG-1"]).stdout, before);
    assert!(itil.ok(&["trait", "list"]).stdout.contains("assignment"));
}

#[test]
fn turning_assignment_on_with_nothing_to_move_only_sets_the_mode() {
    let itil = Itil::empty();
    itil.ok(&["builtin", "set", "assignment", "on"]);
    assert_eq!(
        itil.ok_json(&["builtin", "list"])["builtin"]["assignment"],
        "on"
    );
}
