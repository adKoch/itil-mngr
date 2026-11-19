//! TSK-054: the pack's resource and reservation types, and the default view "reserved" (REQ-003 §2.3, §2.6).
//! The binary reads the clock, so reservation times are written relative to the time the test runs.

mod status_support;

use std::process::Output;

use jiff::tz::TimeZone;
use jiff::{SignedDuration, Timestamp};
use kernel::write_time;
use serde_json::Value;
use status_support::{Status, record_keys, view};

/// A reservation's window in whole hours from when the test runs: (start, end).
type Hours = (i64, i64);

/// A pack database with RES-1 and RES-2, two databases to reserve.
fn with_two_resources() -> Status {
    let status = Status::with_pack();
    for title in ["Test database", "Load database"] {
        let resource = ["--title", title, "--set", "kind=database"];
        let create = ["record", "create", "resource"];
        status.succeeds(None, &[&create[..], &resource].concat());
    }
    status
}

/// The time this many hours from when the test runs, as datetime fields take it.
fn hours_from_now(hours: i64) -> String {
    let offset = SignedDuration::from_hours(hours);
    Timestamp::now().checked_add(offset).unwrap().to_string()
}

/// `record create reservation` of the resource for adam, in JSON.
fn create_reservation(status: &Status, resource: &str, (from, until): Hours) -> Output {
    let resource = format!("resource={resource}");
    let start = format!("start={}", hours_from_now(from));
    let end = format!("end={}", hours_from_now(until));
    let fields = ["--set", &resource, "--set", "holder=adam"];
    let window = ["--set", &start, "--set", &end];
    let create = [
        "--json",
        "record",
        "create",
        "reservation",
        "--title",
        "Load test",
    ];
    status.run(None, &[&create[..], &fields, &window].concat())
}

/// The key of the reservation created, which must be accepted.
fn reserve(status: &Status, resource: &str, window: Hours) -> String {
    let output = create_reservation(status, resource, window);
    assert!(output.status.success(), "{output:?}");
    let created: Value = serde_json::from_slice(&output.stdout).expect("one JSON object");
    created["key"].as_str().expect("the new key").to_owned()
}

#[test]
fn a_new_database_has_the_resource_and_reservation_types() {
    let status = Status::with_pack();

    let listed = status.succeeds(None, &["--json", "type", "list"]);

    let listed: Value = serde_json::from_str(&listed).expect("one JSON object");
    let types = listed["types"].as_array().expect("a list of types");
    for (key, prefix) in [("resource", "RES"), ("reservation", "RSV")] {
        let found = types.iter().find(|listed| listed["key"] == key);
        assert_eq!(found.expect(key)["prefix"], prefix);
    }
}

#[test]
fn the_reservation_trait_shows_its_exclusive_window_on_resource() {
    let status = Status::with_pack();

    let shown = status.succeeds(None, &["--json", "trait", "show", "reservation"]);

    let shown: Value = serde_json::from_str(&shown).expect("one JSON object");
    let rule = serde_json::json!({"on": ["resource"], "start": "start", "end": "end"});
    assert_eq!(shown["exclusive"], rule);
}

#[test]
fn a_new_database_indexes_the_resource_of_reservations() {
    let status = Status::with_pack();

    let listed = status.succeeds(None, &["--json", "index", "list"]);

    let listed: Value = serde_json::from_str(&listed).expect("one JSON object");
    let resource = serde_json::json!({"builtin": false, "name": "resource"});
    let indexes = listed["indexes"].as_array().expect("a list of indexes");
    assert!(indexes.contains(&resource), "{listed}");
}

#[test]
fn a_reservation_without_an_end_is_refused_naming_end() {
    let status = with_two_resources();
    let start = format!("start={}", hours_from_now(0));
    let fields = [
        "--set",
        "resource=RES-1",
        "--set",
        "holder=adam",
        "--set",
        &start,
    ];

    let create = ["record", "create", "reservation", "--title", "No end"];
    let output = status.run(None, &[&create[..], &fields].concat());

    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("end: is required"), "{stderr}");
}

#[test]
fn a_reservation_ending_before_it_starts_is_refused_for_its_window() {
    let status = with_two_resources();

    let output = create_reservation(&status, "RES-1", (2, 1));

    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("end: must be after start"), "{stderr}");
}

/// The exit code of a conflict is TSK-053's; this test checks only that the write is refused naming the holder.
#[test]
fn a_reservation_overlapping_an_open_one_of_the_resource_is_refused_naming_it() {
    let status = with_two_resources();
    let held = reserve(&status, "RES-1", (0, 2));

    let output = create_reservation(&status, "RES-1", (1, 3));

    assert!(!output.status.success(), "{output:?}");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("overlaps") && stderr.contains(&held),
        "{stderr}"
    );
    let listed = status.succeeds(None, &["record", "list", "--type", "reservation"]);
    assert_eq!(listed.lines().count(), 1, "{listed}");
}

#[test]
fn the_reserved_view_shows_reservations_open_now_or_starting_within_a_day() {
    let status = with_two_resources();
    let open_now = reserve(&status, "RES-1", (-1, 1));
    let in_three_hours = reserve(&status, "RES-1", (3, 4));
    // On RES-2: its end and the first one's start are read from the clock a moment apart, so they would overlap.
    reserve(&status, "RES-2", (-3, -1));
    reserve(&status, "RES-1", (48, 50));

    let views = status.views(None);

    let reserved = view(&views, "reserved");
    let expected = [open_now.as_str(), in_three_hours.as_str()];
    assert_eq!(record_keys(reserved), expected);
    for record in reserved["records"].as_array().unwrap() {
        for field in ["resource", "holder", "start", "end"] {
            assert!(!record["fields"][field].is_null(), "{field} in {record}");
        }
    }
}

/// TSK-058: the view's columns sit between the state and the title; `--json` keeps a view's three keys.
#[test]
fn the_reserved_view_prints_resource_holder_start_and_end_as_text() {
    let status = with_two_resources();
    let held = reserve(&status, "RES-2", (-1, 1));
    let shown = status.succeeds(None, &["--json", "record", "show", &held]);
    let fields = &serde_json::from_str::<Value>(&shown).unwrap()["record"]["fields"];
    let window = [&fields["start"], &fields["end"]].map(|time| time.as_str().unwrap());

    let printed = status.succeeds(None, &["status"]);
    let views = status.views(None);

    // The tests' local zone is UTC (`support/mod.rs`); text writes times for people (TSK-060).
    let [start, end] = window.map(|time| write_time(time.parse().unwrap(), &TimeZone::UTC));
    let row = format!(
        "{held}  {:<12}  RES-2  adam  {start}  {end}  Load test",
        "open"
    );
    assert!(
        printed.contains(&format!("Reserved (reserved)\n  {row}\n")),
        "{printed}"
    );
    let reserved = view(&views, "reserved").as_object().unwrap();
    let keys: Vec<&String> = reserved.keys().collect();
    assert_eq!(keys, ["key", "name", "records"]);
}
