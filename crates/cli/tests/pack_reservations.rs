//! TSK-054: the pack's resource and reservation types, and the default view "reserved" (REQ-003 §2.3, §2.6).
//! The binary reads the clock, so reservation times are written relative to the time the test runs.

mod status_support;

use jiff::{SignedDuration, Timestamp};
use serde_json::Value;
use status_support::{Status, record_keys, view};

/// A pack database with RES-1, a database to reserve.
fn with_a_resource() -> Status {
    let status = Status::with_pack();
    let resource = ["--title", "Test database", "--set", "kind=database"];
    status.succeeds(
        None,
        &[&["record", "create", "resource"][..], &resource].concat(),
    );
    status
}

/// The time this many hours from when the test runs, as datetime fields take it.
fn hours_from_now(hours: i64) -> String {
    let offset = SignedDuration::from_hours(hours);
    Timestamp::now().checked_add(offset).unwrap().to_string()
}

/// Reserves RES-1 for adam between the two times, given in hours from now.
fn reserve(status: &Status, from: i64, until: i64) -> String {
    let start = format!("start={}", hours_from_now(from));
    let end = format!("end={}", hours_from_now(until));
    let fields = ["--set", "resource=RES-1", "--set", "holder=adam"];
    let window = ["--set", start.as_str(), "--set", end.as_str()];
    let create = [
        "--json",
        "record",
        "create",
        "reservation",
        "--title",
        "Load test",
    ];
    let printed = status.succeeds(None, &[&create[..], &fields, &window].concat());
    let created: Value = serde_json::from_str(&printed).expect("one JSON object");
    created["key"].as_str().expect("the new key").to_owned()
}

#[test]
fn a_new_database_has_the_resource_and_reservation_types() {
    let status = Status::with_pack();

    let listed: Value =
        serde_json::from_str(&status.succeeds(None, &["--json", "type", "list"])).unwrap();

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
    assert!(
        listed["indexes"].as_array().unwrap().contains(&resource),
        "{listed}"
    );
}

#[test]
fn a_reservation_without_an_end_is_refused_naming_end() {
    let status = with_a_resource();
    let start = format!("start={}", hours_from_now(0));
    let fields = [
        "--set",
        "resource=RES-1",
        "--set",
        "holder=adam",
        "--set",
        &start,
    ];

    let output = status.run(
        None,
        &[
            &["record", "create", "reservation", "--title", "No end"][..],
            &fields,
        ]
        .concat(),
    );

    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("end: is required"), "{stderr}");
}

#[test]
fn a_reservation_ending_before_it_starts_is_refused_for_its_window() {
    let status = with_a_resource();
    let window = [
        format!("start={}", hours_from_now(2)),
        format!("end={}", hours_from_now(1)),
    ];
    let fields = ["--set", "resource=RES-1", "--set", "holder=adam"];
    let times = ["--set", window[0].as_str(), "--set", window[1].as_str()];

    let create = ["record", "create", "reservation", "--title", "Backwards"];
    let output = status.run(None, &[&create[..], &fields, &times].concat());

    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("end: must be after start"), "{stderr}");
}

#[test]
fn the_reserved_view_shows_reservations_open_now_or_starting_within_a_day() {
    let status = with_a_resource();
    let open_now = reserve(&status, -1, 1);
    let in_three_hours = reserve(&status, 3, 4);
    reserve(&status, -3, -1);
    reserve(&status, 48, 50);

    let views = status.views(None);

    let reserved = view(&views, "reserved");
    assert_eq!(
        record_keys(reserved),
        [open_now.as_str(), in_three_hours.as_str()]
    );
    for record in reserved["records"].as_array().unwrap() {
        for field in ["resource", "holder", "start", "end"] {
            assert!(!record["fields"][field].is_null(), "{field} in {record}");
        }
    }
}
