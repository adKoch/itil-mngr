mod records_support;

use records_support::Itil;
use serde_json::{Value, json};

fn itil_with_three_records() -> Itil {
    let itil = Itil::with_change_and_task_types().with_planned_change();
    itil.succeeds(&["record", "create", "change", "--title", "Second"]);
    itil.succeeds(&["record", "create", "task", "--title", "Write"]);
    itil
}

fn keys_of(listed: &Value) -> Vec<&str> {
    let records = listed.as_array().expect("the list is a JSON array");
    records
        .iter()
        .map(|record| record["key"].as_str().unwrap())
        .collect()
}

#[test]
fn records_of_all_types_are_listed_with_their_state() {
    let itil = itil_with_three_records();

    let text = itil.succeeds(&["record", "list"]);

    assert_eq!(
        text,
        "CHG-1  assess        Upgrade DB\nCHG-2  new           Second\nTSK-1  open          Write\n"
    );
}

#[test]
fn the_list_can_be_filtered_by_type_and_state() {
    let itil = itil_with_three_records();

    let by_type = itil.succeeds_with_json(&["record", "list", "--type", "task"]);
    let by_state =
        itil.succeeds_with_json(&["record", "list", "--type", "change", "--state", "assess"]);

    assert_eq!(keys_of(&by_type), ["TSK-1"]);
    assert_eq!(keys_of(&by_state), ["CHG-1"]);
}

#[test]
fn the_list_can_be_filtered_by_trait() {
    let itil = itil_with_three_records();

    let listed = itil.succeeds_with_json(&["record", "list", "--trait", "planned_window"]);

    assert_eq!(keys_of(&listed), ["CHG-1", "CHG-2"]);
}

#[test]
fn an_unknown_trait_or_type_in_a_filter_is_refused() {
    let itil = itil_with_three_records();

    itil.command(&["record", "list", "--trait", "nothing"])
        .assert()
        .code(1);
    itil.command(&["record", "list", "--type", "nothing"])
        .assert()
        .code(1);
}

#[test]
fn an_empty_list_says_so() {
    let itil = Itil::with_change_and_task_types();

    assert_eq!(itil.succeeds(&["record", "list"]), "no records\n");
    assert_eq!(itil.succeeds_with_json(&["record", "list"]), json!([]));
}

#[test]
fn the_history_lists_the_events_in_order_with_old_and_new_values() {
    let itil = Itil::with_change_and_task_types().with_planned_change();
    itil.succeeds(&[
        "record",
        "set",
        "CHG-1",
        "--set",
        "planned_end=2026-11-03T09:00Z",
    ]);

    let text = itil.succeeds(&["record", "history", "CHG-1"]);

    let lines: Vec<&str> = text.lines().collect();
    assert!(lines[0].contains("created CHG-1 \"Upgrade DB\" in new"));
    assert!(lines[1].contains("moved new -> assess"));
    assert!(lines[2].contains("planned_end: \"2026-11-02T09:00Z\" -> \"2026-11-03T09:00Z\""));
}

#[test]
fn the_history_as_json_is_an_array_of_events_with_their_times() {
    let itil = Itil::with_change_and_task_types().with_planned_change();

    let events = itil.succeeds_with_json(&["record", "history", "CHG-1"]);

    let kinds: Vec<&str> = events
        .as_array()
        .unwrap()
        .iter()
        .map(|event| event["kind"].as_str().unwrap())
        .collect();
    assert_eq!(kinds, ["created", "moved"]);
    assert!(events[1]["at"].as_str().unwrap().starts_with("20"));
    assert_eq!(events[1]["event"]["to"], "assess");
}

#[test]
fn the_history_of_the_source_record_shows_its_links_added_and_removed() {
    let itil = Itil::with_change_and_task_types().with_planned_change();
    itil.succeeds(&["record", "create", "task", "--title", "Write"]);
    itil.succeeds(&["link", "add", "TSK-1", "depends_on", "CHG-1"]);
    itil.succeeds(&["link", "remove", "TSK-1", "depends_on", "CHG-1"]);

    let text = itil.succeeds(&["record", "history", "TSK-1"]);
    let events = itil.succeeds_with_json(&["record", "history", "TSK-1"]);

    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 3);
    assert!(lines[1].ends_with("  linked depends_on CHG-1"));
    assert!(lines[2].ends_with("  unlinked depends_on CHG-1"));
    let kinds: Vec<&str> = events
        .as_array()
        .unwrap()
        .iter()
        .map(|event| event["kind"].as_str().unwrap())
        .collect();
    assert_eq!(kinds, ["created", "link_added", "link_removed"]);
    assert_eq!(events[1]["event"]["target_key"], "CHG-1");
    assert_eq!(events[1]["event"]["kind"], "depends_on");
}
