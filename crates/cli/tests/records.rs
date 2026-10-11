mod records_support;

use predicates::prelude::predicate;
use records_support::Itil;
use serde_json::json;

#[test]
fn creating_a_record_prints_its_key() {
    let itil = Itil::with_change_and_task_types();

    let key = itil.succeeds(&[
        "record",
        "create",
        "change",
        "--title",
        "Upgrade DB",
        "--set",
        "change_type=normal",
    ]);

    assert_eq!(key, "CHG-1\n");
}

#[test]
fn creating_a_record_with_json_prints_the_id_the_key_and_the_record() {
    let itil = Itil::with_change_and_task_types();

    let created = itil.succeeds_with_json(&[
        "record",
        "create",
        "change",
        "--title",
        "Upgrade DB",
        "--set",
        "change_type=normal",
    ]);

    assert_eq!(created["key"], "CHG-1");
    assert_eq!(created["id"], created["record"]["id"]);
    assert_eq!(created["record"]["fields"]["change_type"], "normal");
    assert_eq!(created["record"]["state"], "new");
}

#[test]
fn a_value_is_read_by_the_kind_of_its_field() {
    let itil = Itil::with_change_and_task_types();

    let created = itil.succeeds_with_json(&[
        "record",
        "create",
        "task",
        "--title",
        "Write",
        "--set",
        "effort=2.5",
    ]);

    assert_eq!(created["record"]["fields"]["effort"], json!(2.5));
}

#[test]
fn a_value_that_cannot_be_read_is_refused_before_anything_is_saved() {
    let itil = Itil::with_change_and_task_types();

    itil.command(&[
        "record",
        "create",
        "task",
        "--title",
        "Write",
        "--set",
        "effort=lots",
    ])
    .assert()
    .code(1)
    .stderr(predicate::str::contains("effort: \"lots\" is not a number"));

    itil.command(&["record", "show", "TSK-1"]).assert().code(1);
}

#[test]
fn a_record_is_shown_by_its_key_or_its_id() {
    let itil = Itil::with_change_and_task_types().with_planned_change();
    let id = itil.succeeds_with_json(&["record", "show", "CHG-1"])["id"]
        .as_str()
        .unwrap()
        .to_owned();

    let by_id = itil.succeeds(&["record", "show", &id]);

    assert!(by_id.starts_with("CHG-1  Upgrade DB"));
    assert!(by_id.contains("state: assess"));
}

#[test]
fn an_unknown_type_or_record_is_refused_by_name() {
    let itil = Itil::with_change_and_task_types();

    itil.command(&["record", "create", "nothing", "--title", "x"])
        .assert()
        .code(1)
        .stderr("error: there is no type \"nothing\"\n");
    itil.command(&["record", "show", "CHG-9"])
        .assert()
        .code(1)
        .stderr("error: there is no record \"CHG-9\"\n");
}

#[test]
fn a_move_without_the_fields_its_state_requires_is_refused_naming_them() {
    let itil = Itil::with_change_and_task_types().with_planned_change();

    itil.command(&["record", "move", "CHG-1", "authorize"])
        .assert()
        .code(1)
        .stderr(predicate::str::contains("backout_plan"));

    itil.succeeds(&[
        "record",
        "set",
        "CHG-1",
        "--set",
        "backout_plan=restore the dump",
    ]);
    itil.command(&["record", "move", "CHG-1", "authorize"])
        .assert()
        .success()
        .stdout("CHG-1 moved to authorize\n");
}

#[test]
fn a_move_the_workflow_does_not_allow_is_refused() {
    let itil = Itil::with_change_and_task_types().with_planned_change();

    itil.command(&["record", "move", "CHG-1", "closed"])
        .assert()
        .code(1)
        .stderr(predicate::str::contains("does not allow moving"));
}
