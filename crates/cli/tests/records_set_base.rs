//! `record set` on the base record: title, description and tags, checked and logged like field changes.

mod records_support;

use predicates::prelude::predicate;
use records_support::Itil;
use serde_json::{Value, json};

/// A planned change that also has the tag "old".
fn tagged_change() -> Itil {
    let itil = Itil::with_change_and_task_types().with_planned_change();
    itil.succeeds(&["record", "set", "CHG-1", "--tag", "old"]);
    itil
}

fn shown_record(itil: &Itil) -> Value {
    itil.succeeds_with_json(&["record", "show", "CHG-1"])["record"].clone()
}

fn history_json(itil: &Itil) -> Vec<Value> {
    let history = itil.succeeds_with_json(&["record", "history", "CHG-1"]);
    history.as_array().expect("the history is an array").clone()
}

#[test]
fn a_title_and_description_change_is_shown_and_in_the_history() {
    let itil = Itil::with_change_and_task_types().with_planned_change();

    itil.command(&[
        "record",
        "set",
        "CHG-1",
        "--title",
        "New",
        "--description",
        "Text",
    ])
    .assert()
    .success()
    .stdout("CHG-1 updated\n");

    let record = shown_record(&itil);
    assert_eq!(
        (record["title"].as_str(), record["description"].as_str()),
        (Some("New"), Some("Text"))
    );
    let history = itil.succeeds(&["record", "history", "CHG-1"]);
    assert!(
        history.contains("title: \"Upgrade DB\" -> \"New\""),
        "{history}"
    );
    assert!(
        history.contains("description: (none) -> \"Text\""),
        "{history}"
    );
}

#[test]
fn tags_are_added_and_removed_and_kept_in_json() {
    let itil = tagged_change();

    itil.succeeds(&[
        "record", "set", "CHG-1", "--tag", "urgent", "--untag", "old",
    ]);

    assert_eq!(shown_record(&itil)["tags"], json!(["urgent"]));
    let history = itil.succeeds(&["record", "history", "CHG-1"]);
    assert!(
        history.contains("tagged urgent") && history.contains("untagged old"),
        "{history}"
    );
    let last = history_json(&itil).pop().expect("the history has events");
    assert_eq!(last["kind"], "untagged");
    assert_eq!(last["event"]["tag"], "old");
}

#[test]
fn an_empty_or_blank_title_is_refused_naming_title_and_nothing_changes() {
    let itil = tagged_change();
    let before = history_json(&itil).len();

    for title in ["", "  "] {
        itil.command(&[
            "record", "set", "CHG-1", "--title", title, "--tag", "urgent",
        ])
        .assert()
        .code(1)
        .stderr(predicate::str::contains("title"));
    }

    assert_eq!(shown_record(&itil)["title"], "Upgrade DB");
    assert_eq!(shown_record(&itil)["tags"], json!(["old"]));
    assert_eq!(history_json(&itil).len(), before);
}

#[test]
fn a_title_change_with_a_refused_field_saves_nothing_and_lists_every_problem() {
    let itil = Itil::with_change_and_task_types().with_planned_change();
    let before = history_json(&itil).len();
    let arguments = [
        "--json",
        "record",
        "set",
        "CHG-1",
        "--title",
        " ",
        "--set",
        "change_type=weird",
    ];

    let output = itil
        .command(&arguments)
        .assert()
        .code(1)
        .get_output()
        .clone();

    let error: Value = serde_json::from_slice(&output.stderr).expect("stderr is one JSON value");
    let problems = error["problems"].to_string();
    assert!(
        problems.contains("title") && problems.contains("change_type"),
        "{problems}"
    );
    assert_eq!(shown_record(&itil)["title"], "Upgrade DB");
    assert_eq!(history_json(&itil).len(), before);
}

#[test]
fn an_empty_or_blank_tag_is_refused_naming_tag_on_create_and_on_set() {
    let itil = tagged_change();
    let before = history_json(&itil).len();

    for tag in ["", " "] {
        itil.command(&["record", "set", "CHG-1", "--tag", tag])
            .assert()
            .code(1)
            .stderr(predicate::str::contains("tag: is required"));
        itil.command(&["record", "create", "task", "--title", "T", "--tag", tag])
            .assert()
            .code(1)
            .stderr(predicate::str::contains("tag: is required"));
    }

    assert_eq!(shown_record(&itil)["tags"], json!(["old"]));
    assert_eq!(history_json(&itil).len(), before);
}

#[test]
fn a_repeated_tag_on_create_is_held_once() {
    let itil = Itil::with_change_and_task_types();
    let arguments = [
        "record", "create", "task", "--title", "T", "--tag", "a", "--tag", "a", "--tag", "b",
    ];

    let created = itil.succeeds_with_json(&arguments);

    assert_eq!(created["record"]["tags"], json!(["a", "b"]));
}

#[test]
fn a_tag_both_added_and_removed_is_refused_naming_it() {
    let itil = tagged_change();

    itil.command(&["record", "set", "CHG-1", "--tag", "x", "--untag", "x"])
        .assert()
        .code(1)
        .stderr(predicate::str::contains("x: give either --tag or --untag"));
}
