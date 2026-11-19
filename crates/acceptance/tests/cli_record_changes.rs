//! TSK-012 through the binary: checked field changes, workflow moves, listing with filters.

mod cli_support;

use cli_support::{Itil, change};

const START: &str = "planned_start=2026-11-01T09:00Z";
const END_EARLY: &str = "planned_end=2026-10-30T09:00Z";

#[test]
fn a_field_change_that_breaks_a_check_is_refused_with_every_problem_and_the_record_stays_as_it_was()
{
    let itil = Itil::with_types();
    change(&itil, "A");
    itil.ok(&["record", "set", "CHG-1", "--set", START]);
    let before = itil.ok_json(&["record", "show", "CHG-1"]);
    let run = itil.refused(&["record", "set", "CHG-1", "--set", END_EARLY]);
    assert!(run.stderr.contains("planned_end"), "{}", run.stderr);
    assert_eq!(itil.ok_json(&["record", "show", "CHG-1"]), before);
    assert_eq!(
        itil.ok_json(&["record", "history", "CHG-1"])
            .as_array()
            .unwrap()
            .len(),
        2
    );
    // a valid change is saved
    itil.ok(&[
        "record",
        "set",
        "CHG-1",
        "--set",
        "planned_end=2026-11-02T09:00Z",
    ]);
    assert!(
        itil.ok(&["record", "show", "CHG-1", "--utc"])
            .stdout
            .contains("planned_end: 02.11.2026 09:00 UTC")
    );
    // an invalid value by kind
    itil.refused(&["record", "set", "CHG-1", "--set", "change_type=bogus"]);
    itil.refused(&["record", "set", "CHG-1", "--set", "nosuchfield=1"]);
}

#[test]
fn a_move_without_the_required_fields_is_refused_naming_them_and_saved_with_them() {
    let itil = Itil::with_types();
    change(&itil, "A");
    itil.ok(&["record", "move", "CHG-1", "assess"]);
    let run = itil.refused(&["record", "move", "CHG-1", "authorize"]);
    assert!(run.stderr.contains("backout_plan"), "{}", run.stderr);
    assert!(
        itil.ok(&["record", "show", "CHG-1"])
            .stdout
            .contains("state: assess")
    );
    itil.ok(&["record", "set", "CHG-1", "--set", "backout_plan=roll back"]);
    itil.ok(&["record", "set", "CHG-1", "--set", START]);
    itil.ok(&["record", "move", "CHG-1", "authorize"]);
    assert!(
        itil.ok(&["record", "show", "CHG-1"])
            .stdout
            .contains("state: authorize")
    );
    // a move the workflow does not allow
    itil.refused(&["record", "move", "CHG-1", "new"]);
}

#[test]
fn records_are_listed_with_type_state_and_trait_filters_and_json_gives_the_same() {
    let itil = Itil::with_types();
    change(&itil, "A");
    change(&itil, "B");
    itil.ok(&["record", "create", "incident", "--title", "I"]);
    itil.ok(&["record", "move", "CHG-2", "assess"]);
    let keys = |args: &[&str]| -> Vec<String> {
        let mut all = vec!["--json", "record", "list"];
        all.extend_from_slice(args);
        let json = itil.ok(&all).json();
        json.as_array()
            .expect("a JSON array")
            .iter()
            .map(|r| r["key"].as_str().unwrap().to_owned())
            .collect()
    };
    assert_eq!(keys(&["--type", "change", "--state", "assess"]), ["CHG-2"]);
    assert_eq!(keys(&["--type", "change"]), ["CHG-1", "CHG-2"]);
    assert_eq!(keys(&["--trait", "planned_window"]), ["CHG-1", "CHG-2"]);
    assert_eq!(keys(&["--type", "incident"]), ["INC-1"]);
    assert_eq!(keys(&["--state", "new"]), ["CHG-1", "INC-1"]);
    assert_eq!(keys(&["--trait", "vendor", "--state", "assess"]), ["CHG-2"]);
    let text = itil
        .ok(&["record", "list", "--type", "change", "--state", "assess"])
        .stdout;
    assert!(
        text.contains("CHG-2") && !text.contains("CHG-1") && !text.contains("INC-1"),
        "{text}"
    );
}
