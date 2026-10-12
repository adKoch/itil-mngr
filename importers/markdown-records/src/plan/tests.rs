use super::*;

const MAPPING: &str = r#"
description_from_body = true

[[types]]
id_prefix = "TSK-"
type = "task"
fields = { effort = "impact", team = "assignment_group" }

[links]
requirement = "relates_to"
blocked_by = "depends_on"
"#;

fn plan_of(text: &str) -> Result<Plan, Vec<String>> {
    let document = Document::parse(text).unwrap().unwrap();
    plan(&document, &Mapping::parse(MAPPING).unwrap())
}

fn planned_record(text: &str) -> PlannedRecord {
    match plan_of(text) {
        Ok(Plan::Record(record)) => record,
        _ => panic!("expected a record"),
    }
}

#[test]
fn a_mapped_file_plans_its_type_title_fields_and_body() {
    let record = planned_record(
        "---\nid: TSK-7\ntitle: Ship\neffort: 2\nteam: ops\nstatus: x\n---\nThe body.\n",
    );

    assert_eq!(record.source_id, "TSK-7");
    assert_eq!(record.type_key, "task");
    assert_eq!(record.title, "Ship");
    assert_eq!(record.description, "The body.");
    let values: Vec<_> = record
        .values
        .iter()
        .map(|value| (&*value.field, &*value.text))
        .collect();
    assert_eq!(values, [("impact", "2"), ("assignment_group", "ops")]);
}

#[test]
fn references_name_their_kind_and_target() {
    let record = planned_record(
        "---\nid: TSK-7\ntitle: T\nrequirement: REQ-1\nblocked_by: [TSK-1, TSK-2]\n---\n",
    );

    let links: Vec<_> = record
        .references
        .iter()
        .map(|link| (&*link.kind, &*link.target_id))
        .collect();
    assert_eq!(
        links,
        [
            ("depends_on", "TSK-1"),
            ("depends_on", "TSK-2"),
            ("relates_to", "REQ-1")
        ]
    );
}

#[test]
fn a_file_without_an_id_or_a_mapped_type_is_skipped() {
    assert!(matches!(
        plan_of("---\ntitle: T\n---\n"),
        Ok(Plan::Skipped(_))
    ));
    assert!(matches!(
        plan_of("---\nid: ADR-1\ntitle: T\n---\n"),
        Ok(Plan::Skipped(_))
    ));
}

#[test]
fn every_problem_of_a_file_is_listed() {
    let problems = plan_of("---\nid: TSK-7\neffort: {a: 1}\nrequirement: {b: 2}\n---\n")
        .err()
        .unwrap();

    assert_eq!(problems.len(), 3, "{problems:?}");
}

#[test]
fn a_reference_named_twice_is_planned_once() {
    let record = planned_record("---\nid: TSK-7\ntitle: T\nblocked_by: [TSK-1, TSK-1]\n---\n");

    assert_eq!(record.references.len(), 1);
}

const LENIENT_MAPPING: &str = r#"
title_fallback = "id"

[[types]]
id_prefix = "TSK-"
type = "task"
states = { completed = "done" }
"#;

fn lenient_record(text: &str) -> PlannedRecord {
    let document = Document::parse(text).unwrap().unwrap();
    match plan(&document, &Mapping::parse(LENIENT_MAPPING).unwrap()) {
        Ok(Plan::Record(record)) => record,
        _ => panic!("expected a record"),
    }
}

#[test]
fn a_file_without_a_title_takes_the_mappings_fallback() {
    assert_eq!(lenient_record("---\nid: TSK-7\n---\n").title, "TSK-7");
    assert_eq!(
        lenient_record("---\nid: TSK-7\ntitle:\n---\n").title,
        "TSK-7"
    );
}

#[test]
fn a_written_title_wins_over_the_fallback() {
    assert_eq!(
        lenient_record("---\nid: TSK-7\ntitle: Ship\n---\n").title,
        "Ship"
    );
}

#[test]
fn a_status_is_planned_with_the_state_the_rule_translates_it_to() {
    let status = lenient_record("---\nid: TSK-7\nstatus: completed\n---\n")
        .status
        .unwrap();
    assert_eq!(
        (&*status.value, status.state.as_deref()),
        ("completed", Some("done"))
    );

    let untranslated = lenient_record("---\nid: TSK-7\nstatus: someday\n---\n")
        .status
        .unwrap();
    assert_eq!(untranslated.state, None);
}

#[test]
fn a_status_is_left_alone_for_a_rule_without_states_or_a_file_without_one() {
    assert!(
        planned_record("---\nid: TSK-7\ntitle: T\nstatus: x\n---\n")
            .status
            .is_none()
    );
    assert!(lenient_record("---\nid: TSK-7\n---\n").status.is_none());
}
