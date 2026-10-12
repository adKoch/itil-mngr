mod support;

use std::path::Path;

use kernel::{FieldDefinition, FieldKind, NewRecord, RecordType, Trait, Workflow};
use serde_json::{Value, json};
use storage::Database;
use support::Sandbox;

const AT: &str = "2026-10-11T09:00:00Z";

/// "vendor" is used by "change", whose assess state needs "vendor_name"; one change holds a value.
fn sandbox_with_used_vendor_trait() -> (Sandbox, String) {
    let sandbox = Sandbox::new();
    let path = sandbox.path("itil.db");
    let mut database = Database::open(&path).unwrap();
    let name = FieldDefinition::new("vendor_name", FieldKind::Text);
    database
        .add_trait(Trait::new("vendor", "Vendor").with_field(name), AT)
        .unwrap();
    let workflow = Workflow::chain(&["new", "assess", "closed"]);
    let change = RecordType::new("change", "Change", "CHG", workflow)
        .with_trait("vendor")
        .requiring_on("assess", &["vendor_name"]);
    database.add_type(change, AT).unwrap();
    let draft = NewRecord::new("", 0, "First").with_field("vendor_name", json!("Acme"));
    database.create_record("change", draft, AT).unwrap();
    (sandbox, path.display().to_string())
}

fn run_json(sandbox: &Sandbox, database: &str, arguments: &[&str]) -> Value {
    let output = sandbox
        .itil()
        .args(["--db", database, "--json", "trait"])
        .args(arguments)
        .assert()
        .success();
    serde_json::from_slice(&output.get_output().stdout).expect("stdout is one JSON object")
}

#[test]
fn a_removal_without_yes_prints_the_impact_and_changes_nothing() {
    let (sandbox, database) = sandbox_with_used_vendor_trait();

    let output = sandbox
        .itil()
        .args(["--db", &database, "trait", "remove", "vendor"])
        .assert()
        .success();
    let text = String::from_utf8_lossy(&output.get_output().stdout).into_owned();
    assert!(text.contains("types using \"vendor\": change"), "{text}");
    assert!(
        text.contains("required_on rule: change in state assess"),
        "{text}"
    );
    assert!(
        text.contains("records of change holding values: 1"),
        "{text}"
    );

    let listed = run_json(&sandbox, &database, &["list"]);
    assert_eq!(listed["traits"].as_array().map(Vec::len), Some(1));
}

#[test]
fn a_removal_with_yes_removes_the_trait_and_clears_its_fields() {
    let (sandbox, database) = sandbox_with_used_vendor_trait();

    let report = run_json(&sandbox, &database, &["remove", "vendor", "--yes"]);

    assert_eq!(report["removed"], true);
    assert_eq!(report["records_holding_values"][0]["records"], 1);
    let listed = run_json(&sandbox, &database, &["list"]);
    assert_eq!(listed["traits"].as_array().map(Vec::len), Some(0));
    let reopened = Database::open(Path::new(&database)).unwrap();
    let cleared = reopened.record("CHG-1").unwrap();
    assert!(!cleared.fields.contains_key("vendor_name"));
    assert!(reopened.type_catalog().is_ok());
}

#[test]
fn removing_an_unknown_trait_exits_with_1() {
    let sandbox = Sandbox::new();
    let database = sandbox.path("itil.db").display().to_string();
    sandbox
        .itil()
        .args(["--db", &database, "trait", "remove", "ghost", "--yes"])
        .assert()
        .code(1)
        .stderr(predicates::str::starts_with("error: "));
}
