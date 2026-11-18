//! TSK-060: text output writes every time for people in the local zone (`19.11.2026 09:00`), or in UTC with `--utc`
//! or `ITIL_UTC`; JSON keeps the stored times, and the people's form is read back where a time is typed
//! (REQ-003 §6). The tests run at 2026-11-18 10:15 in Warsaw (`records_times_support.rs`).

mod records_times_support;

use jiff::tz::TimeZone;
use kernel::write_time;
use records_times_support::{Itil, WARSAW};
use serde_json::json;

/// A view of every reservation showing its window, so a status row has times whatever the clock says.
const WINDOWS_VIEW: &str = r#"
key = "windows"
name = "Windows"
columns = [{ field = "start" }, { field = "end" }]

[query]
types = ["reservation"]
"#;

/// A database whose dashboard shows only the view "windows", holding one reservation from 09:15 to 11:15 UTC.
fn with_a_reservation_window() -> Itil {
    let itil = Itil::with_pack();
    itil.json(&["record", "create", "resource", "--title", "db"]);
    let window = [
        "--set",
        "resource=RES-1",
        "--set",
        "holder=adam",
        "--set",
        "start=2026-11-18T09:15:00Z",
        "--set",
        "end=2026-11-18T11:15:00Z",
    ];
    let create = ["record", "create", "reservation", "--title", "Load test"];
    itil.json(&[&create[..], &window[..]].concat());
    let view = itil.write("windows.toml", WINDOWS_VIEW);
    itil.json(&["view", "add", view.to_str().expect("a UTF-8 path")]);
    itil.json(&["status", "set", "windows"]);
    itil
}

fn in_warsaw(stored: &serde_json::Value) -> String {
    let moment = stored.as_str().expect("a stored time").parse().unwrap();
    write_time(moment, &TimeZone::posix(WARSAW).unwrap())
}

#[test]
fn record_show_prints_its_times_in_the_local_zone() {
    let itil = Itil::with_pack();
    let key = itil.create_change(&["--set", "planned_start=2026-11-19T08:00:00Z"]);

    let shown = itil.succeeds(&["record", "show", &key]);

    let record = itil.record(&key);
    assert!(
        shown.contains("planned_start: 19.11.2026 09:00\n"),
        "{shown}"
    );
    let created = format!("created: {}\n", in_warsaw(&record["created_at"]));
    let updated = format!("updated: {}\n", in_warsaw(&record["updated_at"]));
    assert!(
        shown.contains(&created) && shown.contains(&updated),
        "{shown}"
    );
}

#[test]
fn record_show_prints_a_text_field_holding_a_time_as_text() {
    let itil = Itil::with_pack();
    let key = itil.create_change(&["--set", "category=2026-11-19T08:00:00Z"]);

    let shown = itil.succeeds(&["record", "show", &key]);

    assert!(
        shown.contains("category: \"2026-11-19T08:00:00Z\"\n"),
        "{shown}"
    );
}

#[test]
fn status_columns_print_their_times_in_the_local_zone() {
    let itil = with_a_reservation_window();

    let status = itil.succeeds(&["status"]);

    assert!(
        status.contains("18.11.2026 10:15  18.11.2026 12:15  Load test"),
        "{status}"
    );
}

#[test]
fn utc_on_the_command_line_prints_the_times_in_utc() {
    let itil = with_a_reservation_window();

    let status = itil.succeeds(&["status", "--utc"]);

    let window = "18.11.2026 09:15 UTC  18.11.2026 11:15 UTC  Load test";
    assert!(status.contains(window), "{status}");
}

#[test]
fn itil_utc_in_the_environment_prints_the_times_in_utc() {
    let itil = with_a_reservation_window();

    let output = itil
        .command(&["record", "show", "RSV-1"])
        .env("ITIL_UTC", "1")
        .output();

    let shown = String::from_utf8(output.expect("the binary runs").stdout).unwrap();
    assert!(shown.contains("start: 18.11.2026 09:15 UTC\n"), "{shown}");
    assert!(shown.contains("end: 18.11.2026 11:15 UTC\n"), "{shown}");
}

#[test]
fn itil_utc_set_to_zero_keeps_the_local_zone() {
    let itil = with_a_reservation_window();

    let output = itil
        .command(&["record", "show", "RSV-1"])
        .env("ITIL_UTC", "0")
        .output();

    let shown = String::from_utf8(output.expect("the binary runs").stdout).unwrap();
    assert!(shown.contains("start: 18.11.2026 10:15\n"), "{shown}");
}

#[test]
fn json_output_keeps_the_stored_times() {
    let itil = with_a_reservation_window();

    let status = itil.json(&["status", "--utc"]);
    let shown = itil.record("RSV-1");

    let listed = &status["views"][0]["records"][0]["fields"];
    assert_eq!(listed["start"], json!("2026-11-18T09:15:00Z"));
    assert_eq!(shown["fields"]["end"], json!("2026-11-18T11:15:00Z"));
}

#[test]
fn a_time_printed_for_people_is_read_back_as_the_same_time() {
    let itil = Itil::with_pack();
    let key = itil.create_change(&[]);

    let local = ["--set", "planned_start=19.11.2026 09:00"];
    let utc = ["--set", "planned_end=19.11.2026 10:00 UTC"];
    itil.json(&[&["record", "set", key.as_str()], &local[..], &utc[..]].concat());

    let fields = &itil.record(&key)["fields"];
    assert_eq!(fields["planned_start"], json!("2026-11-19T08:00:00Z"));
    assert_eq!(fields["planned_end"], json!("2026-11-19T10:00:00Z"));
}

#[test]
fn history_lines_start_with_the_time_for_people() {
    let itil = Itil::with_pack();
    let key = itil.create_change(&[]);

    let history = itil.succeeds(&["record", "history", &key]);

    let events = itil.json(&["record", "history", &key]);
    let first = format!("{}  created {key}", in_warsaw(&events[0]["at"]));
    assert!(history.starts_with(&first), "{history}");
}
