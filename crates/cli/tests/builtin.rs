//! TSK-033: `itil builtin list|set`, and the modes a new database starts with.

mod builtin_support;

use builtin_support::{Itil, text};
use serde_json::json;

#[test]
fn a_new_database_with_the_pack_has_assignment_and_due_on_and_scope_off() {
    let itil = Itil::initialized(&[]);

    let listed = itil.run(&["builtin", "list"]);

    assert_eq!(
        itil.modes(),
        json!({ "scope": "off", "assignment": "on", "due": "on" })
    );
    assert_eq!(
        text(&listed.stdout),
        "scope       off\nassignment  on\ndue         on\n"
    );
}

#[test]
fn an_empty_database_has_every_built_in_trait_off() {
    let itil = Itil::initialized(&["--empty"]);

    assert_eq!(
        itil.modes(),
        json!({ "scope": "off", "assignment": "off", "due": "off" })
    );
}

#[test]
fn a_mode_set_is_kept_and_setting_it_again_changes_nothing() {
    let itil = Itil::initialized(&["--empty"]);

    let set = itil.run(&["builtin", "set", "assignment", "on"]);
    let again = itil.json(&["builtin", "set", "assignment", "on"]);

    assert_eq!(text(&set.stdout), "assignment is now on\n");
    assert_eq!(
        again,
        json!({ "builtin": "assignment", "mode": "on", "changed": false })
    );
    assert_eq!(itil.modes()["assignment"], "on");
}

#[test]
fn enforcing_scope_is_refused_and_the_mode_stays() {
    let itil = Itil::initialized(&[]);

    let refused = itil.run(&["builtin", "set", "scope", "enforced"]);

    assert_eq!(refused.status.code(), Some(1));
    assert_eq!(
        text(&refused.stderr),
        "error: the built-in trait scope cannot be enforced yet\n"
    );
    assert_eq!(itil.modes()["scope"], "off");
}

#[test]
fn an_unknown_trait_or_mode_is_a_usage_error() {
    let itil = Itil::initialized(&[]);

    let trait_refused = itil.run(&["builtin", "set", "priority", "on"]);
    let mode_refused = itil.run(&["builtin", "set", "due", "always"]);

    assert_eq!(trait_refused.status.code(), Some(2));
    assert!(text(&trait_refused.stderr).contains("expected one of scope, assignment, due"));
    assert_eq!(mode_refused.status.code(), Some(2));
    assert!(text(&mode_refused.stderr).contains("expected one of off, on, enforced"));
}
