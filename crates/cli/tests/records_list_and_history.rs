mod records_support;

use std::time::{Duration, Instant};

use kernel::NewRecord;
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
fn records_after_a_gap_in_the_numbers_are_listed() {
    let itil = Itil::with_change_and_task_types().with_planned_change();
    itil.storage()
        .take_next_number("change")
        .expect("a number is taken");
    itil.succeeds(&["record", "create", "change", "--title", "After the gap"]);

    let listed = itil.succeeds_with_json(&["record", "list"]);

    assert_eq!(keys_of(&listed), ["CHG-1", "CHG-3"]);
}

/// The fastest of three runs, so one slow moment of the machine does not count.
fn fastest_run(itil: &Itil, arguments: &[&str]) -> Duration {
    (0..3)
        .map(|_| {
            let started = Instant::now();
            itil.succeeds(arguments);
            started.elapsed()
        })
        .min()
        .expect("there are three runs")
}

/// A second, or twenty times a listing of no records when a loaded machine needs over 50 ms for that: the
/// budget grows with the load, while a listing that slows with the number of records still fails.
fn listing_budget(itil: &Itil) -> Duration {
    let empty_listing = fastest_run(itil, &["record", "list", "--type", "change"]);
    Duration::from_secs(1).max(empty_listing * 20)
}

#[test]
fn a_thousand_records_are_listed_in_under_a_second_on_an_idle_machine() {
    let itil = Itil::with_change_and_task_types();
    let mut storage = itil.storage();
    for number in 1..=1000 {
        let draft = NewRecord::new("", 0, &format!("Task {number}"));
        storage
            .create_record("task", draft, "2026-10-11T10:00:00Z")
            .expect("the record is created");
    }

    let text = itil.succeeds(&["record", "list"]);
    let took = fastest_run(&itil, &["record", "list"]);
    let budget = listing_budget(&itil);

    assert_eq!(text.lines().count(), 1000);
    assert!(text.lines().nth(9).unwrap().starts_with("TSK-10 "));
    assert!(took < budget, "listing took {took:?}, budget {budget:?}");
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
