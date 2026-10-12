//! The importer run as a process against the built `itil` and the sample records (TSK-023).

mod support;

use serde_json::{Value, json};
use support::{Sandbox, text};

fn record(sandbox: &Sandbox, key: &str) -> Value {
    sandbox.itil(&["record", "show", key])["record"].clone()
}

fn links(kind_and_key: &[(&str, &str)]) -> Vec<(String, String)> {
    kind_and_key
        .iter()
        .map(|(kind, key)| (kind.to_string(), key.to_string()))
        .collect()
}

#[test]
fn files_become_records_of_their_mapped_types_and_each_new_key_is_printed() {
    let sandbox = Sandbox::new();

    let imported = sandbox.import_samples("records");

    assert_eq!(imported.code, Some(0), "{}", imported.stderr);
    assert!(imported.line_of("INC-001").ends_with("created INC-1"));
    assert!(imported.line_of("TSK-002").ends_with("created TSK-2"));
    let incident = record(&sandbox, "INC-1");
    assert_eq!(incident["type"], "incident");
    assert_eq!(
        incident["title"],
        "Checkout fails with an expired certificate"
    );
    let fields = json!({"impact": 2, "urgency": 1, "priority": 1, "category": "security", "service": "web shop"});
    assert_eq!(incident["fields"], fields);
    assert!(text(&incident["description"]).ends_with("certificate warning on the checkout page."));
    assert_eq!(record(&sandbox, "CHG-1")["fields"]["change_type"], "normal");
}

#[test]
fn files_the_mapping_does_not_know_are_skipped_without_a_problem() {
    let sandbox = Sandbox::new();

    let imported = sandbox.import_samples("records");

    assert!(
        imported
            .line_of("ADR-001")
            .contains("skipped, no type is mapped for the id ADR-001")
    );
    assert!(
        imported
            .line_of("README")
            .contains("skipped, no front matter")
    );
    assert_eq!(
        sandbox.itil(&["record", "list"]).as_array().unwrap().len(),
        4
    );
}

#[test]
fn references_become_links_between_the_imported_records() {
    let sandbox = Sandbox::new();

    sandbox.import_samples("records");

    assert_eq!(
        sandbox.outgoing_links("CHG-1"),
        links(&[("resolves", "INC-1")])
    );
    let task_links = links(&[("depends_on", "TSK-2"), ("relates_to", "CHG-1")]);
    assert_eq!(sandbox.outgoing_links("TSK-1"), task_links);
    assert_eq!(
        sandbox.outgoing_links("TSK-2"),
        links(&[("relates_to", "CHG-1")])
    );
}

#[test]
fn a_second_run_reports_every_file_as_already_imported_and_changes_nothing() {
    let sandbox = Sandbox::new();
    sandbox.import_samples("records");
    let records_before = sandbox.itil(&["record", "list"]);
    let links_before = sandbox.outgoing_links("TSK-1");

    let imported = sandbox.import_samples("records");

    assert_eq!(imported.code, Some(0), "{}", imported.stderr);
    assert!(
        imported
            .line_of("CHG-001")
            .ends_with("already imported as CHG-1")
    );
    assert_eq!(imported.stdout.matches("already imported").count(), 4);
    assert!(!imported.stdout.contains("created") && !imported.stdout.contains("linked"));
    assert_eq!(sandbox.itil(&["record", "list"]), records_before);
    assert_eq!(sandbox.outgoing_links("TSK-1"), links_before);
}

#[test]
fn a_refused_file_is_reported_with_the_tools_problems_and_the_others_are_imported() {
    let sandbox = Sandbox::new();

    let imported = sandbox.import_samples("refused");

    assert_eq!(imported.code, Some(1));
    assert!(
        imported
            .stderr
            .contains("TSK-011-impact-out-of-range.md: refused"),
        "{}",
        imported.stderr
    );
    assert!(
        imported.stderr.contains("error: impact: must be at most 4"),
        "{}",
        imported.stderr
    );
    assert!(imported.line_of("TSK-010").ends_with("created TSK-1"));
    assert_eq!(
        sandbox.itil(&["record", "list"]).as_array().unwrap().len(),
        1
    );
}
