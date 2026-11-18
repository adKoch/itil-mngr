//! TSK-052: typed times (`+2h`, `today 18:00`, `tomorrow 09:00`) wherever a record command takes a time, read in
//! local time and stored as exact UTC times (REQ-003 §2.2).

mod records_times_support;

use jiff::{SignedDuration, Timestamp};
use records_times_support::{Itil, text};
use serde_json::json;

#[test]
fn a_field_set_relative_to_now_is_stored_and_shown_as_an_exact_utc_time() {
    let itil = Itil::with_pack();

    let key = itil.create_change(&[
        "--set",
        "planned_start=tomorrow 09:00",
        "--set",
        "planned_end=+1d",
    ]);

    let fields = &itil.record(&key)["fields"];
    assert_eq!(fields["planned_start"], json!("2026-11-19T08:00:00Z"));
    assert_eq!(fields["planned_end"], json!("2026-11-19T09:15:00Z"));
    let shown = text(&itil.run(&["record", "show", &key]).stdout);
    assert!(
        shown.contains("planned_start: \"2026-11-19T08:00:00Z\""),
        "{shown}"
    );
}

#[test]
fn record_set_reads_typed_times_for_fields_and_the_due() {
    let itil = Itil::with_pack();
    let key = itil.create_change(&[]);

    let options = ["--set", "planned_start=today 14:00", "--due", "tomorrow"];
    itil.json(&[&["record", "set", key.as_str()], &options[..]].concat());

    let record = itil.record(&key);
    assert_eq!(
        record["fields"]["planned_start"],
        json!("2026-11-18T13:00:00Z")
    );
    assert_eq!(record["builtin"]["due"], json!("2026-11-18T23:00:00Z"));
}

#[test]
fn record_set_lists_an_unreadable_due_with_the_other_problems() {
    let itil = Itil::with_pack();
    let key = itil.create_change(&[]);
    let options = [
        "--due",
        "soon",
        "--set",
        "planned_start=later",
        "--set",
        "planned_end=today 09:00",
        "--set",
        "planned_start=tomorrow",
    ];

    let output = itil.run(&[&["record", "set", key.as_str()], &options[..]].concat());

    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let lines: Vec<String> = text(&output.stderr).lines().map(str::to_owned).collect();
    assert!(
        lines[0].starts_with("error: --due: cannot read time \"soon\""),
        "{lines:?}"
    );
    assert!(
        lines[1].starts_with("error: planned_start: cannot read time \"later\""),
        "{lines:?}"
    );
    assert!(lines[2].starts_with("error: planned_end:"), "{lines:?}");
}

#[test]
fn the_due_is_counted_from_the_command_and_the_filters_from_local_time() {
    let itil = Itil::with_pack();
    let soon = itil.create_change(&["--due", "+2h", "--set", "planned_start=today 17:00"]);
    let later = itil.create_change(&["--due", "+1w", "--set", "planned_start=today 19:00"]);

    assert_eq!(
        itil.record(&soon)["builtin"]["due"],
        json!("2026-11-18T11:15:00Z")
    );
    assert_eq!(
        itil.listed(&["--where", "planned_start<today 18:00"]),
        std::slice::from_ref(&soon)
    );
    assert_eq!(itil.listed(&["--due-before", "tomorrow"]), [soon]);
    assert_eq!(itil.listed(&["--where", "due>+1d"]), [later]);
}

#[test]
fn an_unreadable_time_is_refused_naming_the_field_the_input_and_the_forms() {
    let itil = Itil::with_pack();

    let output = itil.run(&[
        "record",
        "create",
        "change",
        "--title",
        "X",
        "--set",
        "planned_start=soon",
    ]);

    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let error = text(&output.stderr);
    assert!(error.contains("planned_start"), "{error}");
    assert!(error.contains("\"soon\""), "{error}");
    assert!(error.contains("today or tomorrow"), "{error}");
}

#[test]
fn exact_times_are_stored_as_typed() {
    let itil = Itil::with_pack();
    let exact = [
        "2026-11-20T09:00+01:00",
        "2026-11-21T08:00Z",
        "2026-11-21T08:00:00.250Z",
    ];

    let key = itil.create_change(&[
        "--set",
        &format!("planned_start={}", exact[0]),
        "--set",
        &format!("planned_end={}", exact[1]),
        "--due",
        exact[2],
    ]);

    let record = itil.record(&key);
    assert_eq!(record["fields"]["planned_start"], json!(exact[0]));
    assert_eq!(record["fields"]["planned_end"], json!(exact[1]));
    assert_eq!(record["builtin"]["due"], json!(exact[2]));
}

#[test]
fn without_itil_now_a_typed_time_counts_from_the_clock() {
    let itil = Itil::with_pack();
    let before = Timestamp::now();

    let created = itil
        .on_the_clock(&[
            "--json", "record", "create", "change", "--title", "X", "--due", "+1h",
        ])
        .output()
        .expect("the binary runs");

    let after = Timestamp::now();
    let created: serde_json::Value = serde_json::from_slice(&created.stdout).expect("JSON");
    let due: Timestamp = created["record"]["builtin"]["due"]
        .as_str()
        .and_then(|due| due.parse().ok())
        .expect("the due is an exact time");
    let hour = SignedDuration::from_hours(1);
    assert!(before + hour <= due && due <= after + hour, "{due}");
}

#[test]
fn an_itil_now_that_is_no_exact_time_is_refused() {
    let itil = Itil::with_pack();

    let output = itil
        .on_the_clock(&["record", "list", "--due-before", "+1h"])
        .env("ITIL_NOW", "tomorrow")
        .output()
        .expect("the binary runs");

    assert_eq!(output.status.code(), Some(1));
    assert!(text(&output.stderr).contains("ITIL_NOW \"tomorrow\" is not an exact time"));
}
