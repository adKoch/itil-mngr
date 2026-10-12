mod support;

use kernel::{FieldDefinition, FieldKind, NewRecord, RecordType, Trait, Workflow};
use std::path::Path;

use serde_json::{Value, json};
use storage::Database;
use support::Sandbox;

const AT: &str = "2026-10-11T09:00:00Z";

/// "vendor" was used by "change", whose assess state needed "vendor_name", and was removed while
/// CHG-1 held "Acme".
fn sandbox_with_removed_vendor_trait() -> (Sandbox, String) {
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
    database.remove_trait("vendor", AT).unwrap();
    (sandbox, path.display().to_string())
}

fn run(sandbox: &Sandbox, database: &str, arguments: &[&str]) -> String {
    let output = sandbox
        .itil()
        .args(["--db", database])
        .args(arguments)
        .assert()
        .success();
    String::from_utf8_lossy(&output.get_output().stdout).into_owned()
}

fn run_json(sandbox: &Sandbox, database: &str, arguments: &[&str]) -> Value {
    let text = run(sandbox, database, &[&["--json"], arguments].concat());
    serde_json::from_str(&text).expect("stdout is one JSON object")
}

#[test]
fn a_restore_without_yes_prints_the_impact_and_changes_nothing() {
    let (sandbox, database) = sandbox_with_removed_vendor_trait();

    let text = run(&sandbox, &database, &["trait", "restore", "vendor"]);

    assert!(
        text.contains("types to use \"vendor\" again: change"),
        "{text}"
    );
    assert!(
        text.contains("required_on rule: change in state assess"),
        "{text}"
    );
    assert!(
        text.contains("records getting values back: CHG-1"),
        "{text}"
    );
    let listed = run_json(&sandbox, &database, &["trait", "list"]);
    assert_eq!(listed["traits"], json!([]));
}

#[test]
fn a_restore_with_yes_brings_the_trait_and_the_values_back() {
    let (sandbox, database) = sandbox_with_removed_vendor_trait();

    let report = run_json(
        &sandbox,
        &database,
        &["trait", "restore", "vendor", "--yes"],
    );

    assert_eq!(report["restored"], true);
    assert_eq!(report["records_getting_values"], json!(["CHG-1"]));
    let shown = run_json(&sandbox, &database, &["trait", "show", "vendor"]);
    assert_eq!(shown["key"], "vendor");
    let reopened = Database::open(Path::new(&database)).unwrap();
    let record = reopened.record("CHG-1").unwrap();
    assert_eq!(record.fields["vendor_name"], "Acme");
    let history = run(&sandbox, &database, &["record", "history", "CHG-1"]);
    assert!(
        history.contains("vendor_name: (none) -> \"Acme\""),
        "{history}"
    );
}

#[test]
fn a_restore_that_would_clash_exits_with_1_naming_the_clash() {
    let (sandbox, database) = sandbox_with_removed_vendor_trait();
    let supplier = Trait::new("vendor", "Supplier");
    let mut opened = Database::open(Path::new(&database)).unwrap();
    opened.add_trait(supplier, AT).unwrap();

    sandbox
        .itil()
        .args(["--db", &database, "trait", "restore", "vendor", "--yes"])
        .assert()
        .code(1)
        .stderr(predicates::str::contains("trait \"vendor\" already exists"));
}

#[test]
fn restoring_a_trait_never_removed_exits_with_1_naming_it() {
    let (sandbox, database) = sandbox_with_removed_vendor_trait();

    sandbox
        .itil()
        .args(["--db", &database, "trait", "restore", "ghost"])
        .assert()
        .code(1)
        .stderr(predicates::str::contains(
            "trait \"ghost\" has no removal to undo",
        ));
}
