//! TSK-033: built-in values that are refused: a value whose built-in trait is off, an unknown scope, and a value
//! given to two options that would undo each other.

mod builtin_support;

use builtin_support::{Itil, text};

#[test]
fn a_scope_while_scope_is_off_is_refused_naming_it_and_nothing_is_saved() {
    let itil = Itil::with_assigned_incident();

    let refused = itil.run(&[
        "record",
        "set",
        "INC-1",
        "--scope",
        "x",
        "--assignee",
        "eve",
    ]);
    let created = itil.run(&["record", "create", "task", "--title", "T", "--scope", "x"]);

    for output in [&refused, &created] {
        assert_eq!(output.status.code(), Some(1));
        assert_eq!(
            text(&output.stderr),
            "error: scope: cannot be set while the built-in trait scope is off\n"
        );
    }
    assert_eq!(itil.builtin_of("INC-1")["assignee"], "adam");
}

#[test]
fn a_scope_that_is_not_known_is_refused_naming_it() {
    let itil = Itil::with_assigned_incident();
    itil.succeeds(&["builtin", "set", "scope", "on"]);

    let refused = itil.run(&["record", "set", "INC-1", "--scope", "payments"]);

    assert_eq!(refused.status.code(), Some(1));
    assert!(text(&refused.stderr).contains("\"payments\" is not a known scope"));
}

#[test]
fn an_unreadable_value_is_listed_with_a_value_whose_trait_is_off() {
    let itil = Itil::with_assigned_incident();

    let refused = itil.run(&[
        "record",
        "set",
        "INC-1",
        "--set",
        "impact=high",
        "--scope",
        "x",
    ]);

    assert_eq!(refused.status.code(), Some(1));
    assert_eq!(
        text(&refused.stderr),
        "error: impact: \"high\" is not a number\n\
         error: scope: cannot be set while the built-in trait scope is off\n"
    );
}

#[test]
fn a_value_given_to_its_option_and_to_clear_is_refused_naming_it() {
    let itil = Itil::with_assigned_incident();

    let arguments = ["--group", "ops", "--clear", "assignment_group"];
    let refused = itil.run(&[&["record", "set", "INC-1"], &arguments[..]].concat());

    assert_eq!(refused.status.code(), Some(1));
    let problem = "assignment_group: give either its option or --clear, not both";
    assert!(text(&refused.stderr).contains(problem));
}

#[test]
fn a_value_given_to_its_option_and_to_set_is_refused_on_create_and_set() {
    let itil = Itil::with_assigned_incident();
    let both = ["--assignee", "a", "--set", "assignee=b"];

    let set = itil.run(&[&["record", "set", "INC-1"], &both[..]].concat());
    let created = itil.run(&[&["record", "create", "task", "--title", "T"], &both[..]].concat());

    for output in [&set, &created] {
        assert_eq!(output.status.code(), Some(1));
        assert_eq!(
            text(&output.stderr),
            "error: assignee: give either its option or --set, not both\n"
        );
    }
    assert_eq!(itil.builtin_of("INC-1")["assignee"], "adam");
    assert!(text(&itil.run(&["record", "show", "TSK-1"]).stderr).contains("TSK-1"));
}

#[test]
fn with_assignment_enforced_an_unknown_assignee_is_refused_and_a_known_user_is_taken() {
    let itil = Itil::with_assigned_incident();
    itil.succeeds(&["user", "add", "bob", "--name", "Bob"]);
    itil.succeeds(&["builtin", "set", "assignment", "enforced"]);

    let refused = itil.run(&["record", "set", "INC-1", "--assignee", "bbo"]);
    itil.succeeds(&["record", "set", "INC-1", "--assignee", "bob"]);

    assert_eq!(refused.status.code(), Some(1));
    assert_eq!(
        text(&refused.stderr),
        "error: assignee: \"bbo\" is not a known user\n"
    );
    assert_eq!(itil.changes_of("INC-1"), ["assignee: \"adam\" -> \"bob\""]);
}
