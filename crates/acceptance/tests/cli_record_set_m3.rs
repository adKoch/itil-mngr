//! TSK-020 and TSK-025 through the binary: several changes in one `record set`, the refusal and its heading, listing.

mod m3_support;

use m3_support::Itil;

fn itil_with_change() -> Itil {
    let itil = Itil::with_pack();
    itil.ok(&[
        "record",
        "create",
        "change",
        "--title",
        "Window",
        "--set",
        "change_type=normal",
        "--set",
        "planned_start=2026-11-02T09:00:00Z",
        "--set",
        "planned_end=2026-11-02T10:00:00Z",
    ]);
    itil
}

fn history(itil: &Itil) -> String {
    itil.ok(&["record", "history", "CHG-1"]).stdout
}

#[test]
fn two_changes_valid_only_together_are_saved() {
    let itil = itil_with_change();
    itil.ok(&[
        "record",
        "set",
        "CHG-1",
        "--set",
        "planned_end=2026-11-02T08:30:00Z",
        "--set",
        "planned_start=2026-11-02T08:00:00Z",
    ]);
    let shown = itil.ok(&["record", "show", "CHG-1", "--utc"]).stdout;
    assert!(
        shown.contains("02.11.2026 08:30 UTC") && shown.contains("02.11.2026 08:00 UTC"),
        "{shown}"
    );
}

#[test]
fn a_refused_set_lists_every_problem_and_changes_nothing() {
    let itil = itil_with_change();
    let shown = itil.ok(&["record", "show", "CHG-1"]).stdout;
    let log = history(&itil);
    let run = itil.refused(&[
        "record",
        "set",
        "CHG-1",
        "--set",
        "planned_end=2026-11-02T07:00:00Z",
        "--set",
        "planned_start=notadate",
        "--set",
        "no_such=1",
        "--set",
        "impact=9",
    ]);
    for problem in ["planned_start", "no_such", "impact"] {
        assert!(run.stderr.contains(problem), "{problem}: {}", run.stderr);
    }
    assert_eq!(itil.ok(&["record", "show", "CHG-1"]).stdout, shown);
    assert_eq!(history(&itil), log);
}

#[test]
fn one_json_heading_for_unreadable_and_kernel_refused_sets() {
    let itil = itil_with_change();
    let unreadable = itil.run(&[
        "--json",
        "record",
        "set",
        "CHG-1",
        "--set",
        "planned_start=nodate",
    ]);
    let kernel = itil.run(&["--json", "record", "set", "CHG-1", "--set", "impact=9"]);
    let mixed = itil.run(&[
        "--json",
        "record",
        "set",
        "CHG-1",
        "--set",
        "planned_start=nodate",
        "--set",
        "impact=9",
    ]);
    for run in [&unreadable, &kernel, &mixed] {
        assert_eq!(run.code, 1);
    }
    let heading = unreadable.error_json()["error"].clone();
    assert_eq!(kernel.error_json()["error"], heading);
    assert_eq!(mixed.error_json()["error"], heading);
    assert_eq!(mixed.error_json()["problems"].as_array().unwrap().len(), 2);
    assert_eq!(
        unreadable.error_json()["problems"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    assert_eq!(kernel.error_json()["problems"].as_array().unwrap().len(), 1);
}

#[test]
fn setting_and_clearing_one_field_together_is_refused_naming_it() {
    let itil = itil_with_change();
    itil.ok(&["record", "set", "CHG-1", "--set", "backout_plan=old"]);
    let log = history(&itil);
    let run = itil.refused(&[
        "record",
        "set",
        "CHG-1",
        "--clear",
        "backout_plan",
        "--set",
        "backout_plan=x",
    ]);
    assert!(run.stderr.contains("backout_plan"), "{}", run.stderr);
    assert!(itil.ok(&["record", "show", "CHG-1"]).stdout.contains("old"));
    assert_eq!(history(&itil), log);
}

#[test]
fn clearing_an_unknown_field_is_refused_and_an_empty_one_is_unchanged() {
    let itil = itil_with_change();
    let log = history(&itil);
    let run = itil.refused(&["record", "set", "CHG-1", "--clear", "no_such_field"]);
    assert!(run.stderr.contains("no_such_field"), "{}", run.stderr);
    assert!(
        itil.ok(&["record", "set", "CHG-1", "--clear", "backout_plan"])
            .stdout
            .contains("unchanged")
    );
    assert_eq!(history(&itil), log);
}

#[test]
fn listing_filters_give_the_matching_records() {
    let itil = itil_with_change();
    itil.ok(&["record", "create", "incident", "--title", "Down"]);
    itil.ok(&["record", "create", "incident", "--title", "Slow"]);
    itil.ok(&["record", "move", "INC-2", "in_progress"]);
    let keys = |arguments: &[&str]| -> Vec<String> {
        let mut all = vec!["record", "list"];
        all.extend_from_slice(arguments);
        let json = itil.ok_json(&all);
        json.as_array()
            .unwrap()
            .iter()
            .map(|r| r["key"].as_str().unwrap().to_owned())
            .collect()
    };
    assert_eq!(
        keys(&[]),
        ["CHG-1", "INC-1", "INC-2"],
        "all records in key order"
    );
    assert_eq!(keys(&["--type", "incident"]), ["INC-1", "INC-2"]);
    assert_eq!(keys(&["--state", "in_progress"]), ["INC-2"]);
    assert_eq!(keys(&["--type", "incident", "--state", "new"]), ["INC-1"]);
    assert_eq!(keys(&["--trait", "planned_window"]), ["CHG-1"]);
    let text = itil.ok(&["record", "list"]).stdout;
    assert_eq!(text.lines().count(), 3, "{text}");
}

#[test]
fn a_blank_title_is_refused_on_create_and_nothing_is_saved() {
    let itil = Itil::with_pack();
    for title in ["", "   "] {
        let run = itil.refused(&["record", "create", "incident", "--title", title]);
        assert!(run.stderr.contains("title"), "{}", run.stderr);
    }
    assert!(
        itil.ok_json(&["record", "list"])
            .as_array()
            .unwrap()
            .is_empty()
    );
}
