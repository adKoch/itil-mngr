//! Real records that are not strict: loose front-matter lines, no title, a status to carry over (TSK-028).

mod support;

use serde_json::Value;
use support::{Imported, Sandbox, samples, text};

fn import_lenient(sandbox: &Sandbox) -> Imported {
    let mapping = samples().join("lenient-mapping.toml");
    sandbox.import_with_mapping(&samples().join("lenient"), &mapping)
}

fn record(sandbox: &Sandbox, key: &str) -> Value {
    sandbox.itil(&["record", "show", key])["record"].clone()
}

/// `(from, to)` of every move in the record's history, oldest first.
fn moves(sandbox: &Sandbox, key: &str) -> Vec<(String, String)> {
    let history = sandbox.itil(&["record", "history", key]);
    let events = history.as_array().expect("a history");
    events
        .iter()
        .filter(|entry| entry["kind"] == "moved")
        .map(|entry| (text(&entry["event"]["from"]), text(&entry["event"]["to"])))
        .collect()
}

fn pairs(states: &[(&str, &str)]) -> Vec<(String, String)> {
    states
        .iter()
        .map(|(from, to)| (from.to_string(), to.to_string()))
        .collect()
}

#[test]
fn a_line_that_is_not_yaml_is_read_as_the_text_after_its_first_colon_and_named() {
    let sandbox = Sandbox::new();

    let imported = import_lenient(&sandbox);

    let file = "TSK-020-loose-front-matter.md";
    for line in [4, 5] {
        let note = format!(
            "{file}: line {line} is not valid YAML, its value is the text after the first \": \""
        );
        assert!(imported.stdout.contains(&note), "{}", imported.stdout);
    }
    assert!(imported.stdout.contains(&format!("{file}: created TSK-1")));
    let builtin = &record(&sandbox, "TSK-1")["builtin"];
    assert_eq!(builtin["assignment_group"], "platform (rota: nights)");
}

#[test]
fn a_file_without_a_title_takes_the_first_heading_when_the_mapping_says_so() {
    let sandbox = Sandbox::new();

    import_lenient(&sandbox);

    let title = &record(&sandbox, "TSK-2")["title"];
    assert_eq!(title, "TSK-021 — Archive the old certificates");
}

#[test]
fn a_translated_status_moves_the_record_step_by_step_to_its_state() {
    let sandbox = Sandbox::new();

    let imported = import_lenient(&sandbox);

    assert_eq!(record(&sandbox, "TSK-2")["state"], "done");
    let expected = pairs(&[("open", "in_progress"), ("in_progress", "done")]);
    assert_eq!(moves(&sandbox, "TSK-2"), expected);
    assert!(
        imported
            .stdout
            .contains("TSK-021-title-from-heading.md: moved TSK-2 to done")
    );
    assert_eq!(record(&sandbox, "TSK-1")["state"], "in_progress");
}

#[test]
fn a_status_without_a_reachable_state_is_refused_and_the_record_stays_put() {
    let sandbox = Sandbox::new();

    let imported = import_lenient(&sandbox);

    assert_eq!(imported.code, Some(1));
    let refusals = [
        "TSK-022-status-without-state.md: refused\n  error: status \"someday\": the mapping names no state for it\n  error: TSK-3 stays in open",
        "TSK-023-state-not-in-workflow.md: refused\n  error: status \"parked\": the task workflow has no state parked\n  error: TSK-4 stays in open",
        "error: CHG-1 stays in assess",
    ];
    for refusal in refusals {
        assert!(imported.stderr.contains(refusal), "{}", imported.stderr);
    }
    assert_eq!(record(&sandbox, "TSK-3")["state"], "open");
    assert!(moves(&sandbox, "TSK-4").is_empty());
    assert_eq!(record(&sandbox, "CHG-1")["state"], "assess");
}

#[test]
fn a_second_run_reports_every_file_as_already_imported_and_moves_nothing() {
    let sandbox = Sandbox::new();
    import_lenient(&sandbox);
    let records_before = sandbox.itil(&["record", "list"]);

    let imported = import_lenient(&sandbox);

    assert_eq!(imported.code, Some(0), "{}", imported.stderr);
    assert_eq!(imported.stdout.matches("already imported").count(), 5);
    assert!(!imported.stdout.contains("created") && !imported.stdout.contains("moved"));
    assert_eq!(sandbox.itil(&["record", "list"]), records_before);
}
