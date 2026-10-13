//! `itil scope add|list`: scopes as data, kept in the database file and known to record changes.

mod records_support;

use kernel::{BuiltinEdit, BuiltinMode, BuiltinTrait, BuiltinValue, RecordEdit};
use predicates::prelude::predicate;
use records_support::Itil;
use serde_json::json;

const LATER: &str = "2026-10-13T10:00:00Z";

fn with_checkout() -> Itil {
    let itil = Itil::with_change_and_task_types();
    itil.succeeds(&["scope", "add", "checkout", "--name", "Checkout platform"]);
    itil
}

#[test]
fn an_added_scope_is_listed_in_text_and_json() {
    let itil = with_checkout();
    itil.succeeds(&[
        "scope",
        "add",
        "billing",
        "--name",
        "Billing",
        "--description",
        "Invoices",
    ]);

    let text = itil.succeeds(&["scope", "list"]);
    let listed = itil.succeeds_with_json(&["scope", "list"]);

    assert_eq!(
        text,
        "checkout  Checkout platform\nbilling  Billing  (Invoices)\n"
    );
    assert_eq!(
        listed,
        json!({"scopes": [
            {"key": "checkout", "name": "Checkout platform", "description": ""},
            {"key": "billing", "name": "Billing", "description": "Invoices"},
        ]})
    );
}

#[test]
fn adding_prints_the_scope_as_stored() {
    let itil = Itil::with_change_and_task_types();

    let text = itil.succeeds(&["scope", "add", "checkout", "--name", "Checkout platform"]);
    let added = itil.succeeds_with_json(&["scope", "add", "billing", "--name", "Billing"]);

    assert_eq!(text, "added scope checkout  Checkout platform\n");
    assert_eq!(
        added,
        json!({"key": "billing", "name": "Billing", "description": ""})
    );
}

#[test]
fn a_key_in_use_is_refused_naming_it() {
    let itil = with_checkout();

    itil.command(&["scope", "add", "checkout", "--name", "Other"])
        .assert()
        .code(1)
        .stdout("")
        .stderr("error: scope \"checkout\" already exists\n");
    let listed = itil.succeeds_with_json(&["scope", "list"]);
    assert_eq!(listed["scopes"].as_array().map(Vec::len), Some(1));
}

#[test]
fn a_key_with_a_space_is_refused_in_json() {
    let itil = Itil::with_change_and_task_types();

    itil.command(&["--json", "scope", "add", "check out", "--name", "Checkout"])
        .assert()
        .code(1)
        .stderr(predicate::str::contains(
            r#"scope key \"check out\" cannot hold spaces"#,
        ));
}

#[test]
fn a_record_change_knows_the_added_scopes() {
    let itil = with_checkout();
    itil.succeeds(&["record", "create", "change", "--title", "Upgrade"]);
    let mut storage = itil.storage();
    storage
        .set_builtin_mode(BuiltinTrait::Scope, BuiltinMode::On, LATER)
        .expect("scope is turned on");
    let scoped = |scope: &str| {
        vec![RecordEdit::Builtin(BuiltinEdit::set(
            BuiltinValue::Scope,
            scope,
        ))]
    };

    let refusal = storage
        .change_record("CHG-1", scoped("chekout"), LATER)
        .unwrap_err();
    let accepted = storage.change_record("CHG-1", scoped("checkout"), LATER);

    assert!(
        refusal
            .to_string()
            .contains(r#""chekout" is not a known scope"#),
        "{refusal}"
    );
    assert!(accepted.is_ok());
}
