//! TSK-052: typed times in --set, --where and --due.

mod v03_support;

#[allow(unused_imports)]
use v03_support::*;

const CHANGE_AT: &str = "2026-11-18T09:15:00Z";

fn shown_field(itil: &Itil, key: &str, field: &str) -> String {
    let shown = at(itil, &["--json", "record", "show", key]).json();
    shown["record"]["fields"][field]
        .as_str()
        .unwrap()
        .to_string()
}

#[test]
fn set_reads_typed_times_in_local_time_and_stores_utc() {
    let itil = Itil::with_pack();
    let sets = [("planned_start", "tomorrow 09:00"), ("planned_end", "+1d")];
    let created = at_create(&itil, "change", &sets);
    assert_eq!(created.code, 0, "{}", created.stderr);
    let key = created.stdout.trim().to_string();
    assert_eq!(
        shown_field(&itil, &key, "planned_start"),
        "2026-11-19T08:00:00Z"
    );
    assert_eq!(
        shown_field(&itil, &key, "planned_end"),
        "2026-11-19T09:15:00Z"
    );
    let exact = "planned_end=2026-11-20T09:00+01:00";
    let again = at(&itil, &["record", "set", &key, "--set", exact]);
    assert_eq!(again.code, 0, "{}", again.stderr);
    // an exact time is kept as typed, as in 0.2
    assert_eq!(
        shown_field(&itil, &key, "planned_end"),
        "2026-11-20T09:00+01:00"
    );
    assert!(CHANGE_AT.ends_with('Z'));
}

#[test]
fn unreadable_times_exit_1_naming_field_input_and_forms() {
    let itil = Itil::with_pack();
    let run = at_create(&itil, "change", &[("planned_start", "soon")]);
    assert_eq!(run.code, 1);
    for word in ["planned_start", "soon", "+2h"] {
        assert!(run.stderr.contains(word), "{word}: {}", run.stderr);
    }
}

#[test]
fn where_compares_against_a_local_time_of_day() {
    let itil = Itil::with_pack();
    // now 09:15Z is 10:15 in Warsaw; today 18:00 local is 17:00Z
    let early = at_create(&itil, "change", &[("planned_start", "2026-11-18T16:59Z")]);
    at_create(&itil, "change", &[("planned_start", "2026-11-18T17:01Z")]);
    let listed = at(
        &itil,
        &[
            "--json",
            "record",
            "list",
            "--where",
            "planned_start<today 18:00",
        ],
    );
    assert_eq!(listed.code, 0, "{}", listed.stderr);
    assert_eq!(listed_keys(&listed), vec![early.stdout.trim().to_string()]);
}

#[test]
fn due_and_due_before_take_typed_times() {
    let itil = Itil::with_pack();
    let due = at(
        &itil,
        &[
            "record", "create", "incident", "--title", "d", "--due", "+2h",
        ],
    );
    assert_eq!(due.code, 0, "{}", due.stderr);
    let key = due.stdout.trim();
    let shown = at(&itil, &["--json", "record", "show", key])
        .json()
        .to_string();
    assert!(shown.contains("2026-11-18T11:15:00Z"), "{shown}");
    let before = at(&itil, &["record", "list", "--due-before", "+3h"]);
    assert!(before.stdout.contains(key), "{}", before.stdout);
    let none = at(&itil, &["record", "list", "--due-before", "+1h"]);
    assert!(!none.stdout.contains(key), "{}", none.stdout);
}
