//! TSK-053: a write refused because its exclusive window is taken exits with code 3 and names each record in the
//! way, what it holds, who holds it and until when (REQ-003 §2.1).

#[path = "conflicts_support.rs"]
mod conflicts_support;

use conflicts_support::*;
use serde_json::json;

/// Alice holds DB-3 from 10:00 to 14:30 (RSV-1).
fn taken_by_alice() -> Reservations {
    let reservations = Reservations::new(HELD_BOOKING);
    let alice = reservations.reserve("DB-3", ("10:00", "14:30"), &["--set", "holder=alice"]);
    assert!(alice.status.success(), "{alice:?}");
    reservations
}

#[test]
fn a_taken_window_exits_with_3_naming_the_holder_and_the_end() {
    let reservations = taken_by_alice();

    let refused = reservations.reserve("DB-3", ("12:00", "13:00"), &[]);

    assert_eq!(exit_code(&refused), Some(3));
    let expected = format!(
        "error: DB-3 is held by alice from {} until {} (RSV-1)\n",
        time("10:00"),
        time("14:30")
    );
    assert_eq!(stderr(&refused), expected);
}

#[test]
fn json_lists_each_conflicting_record_with_its_holder_and_window() {
    let reservations = taken_by_alice();
    let bob = reservations.reserve("DB-3", ("15:00", "16:00"), &["--set", "holder=bob"]);
    assert!(bob.status.success(), "{bob:?}");

    let refused = reservations.reserve("DB-3", ("14:00", "15:30"), &["--json"]);

    assert_eq!(exit_code(&refused), Some(3));
    let conflicts = &stderr_json(&refused)["conflicts"];
    assert_eq!(conflicts.as_array().map(Vec::len), Some(2));
    assert_eq!(conflicts[0]["key"], "RSV-1");
    assert_eq!(conflicts[0]["holder"], "alice");
    assert_eq!(conflicts[0]["start"], time("10:00"));
    assert_eq!(conflicts[0]["end"], time("14:30"));
    assert_eq!(conflicts[1]["key"], "RSV-2");
    assert_eq!(conflicts[1]["holder"], "bob");
    assert_eq!(conflicts[0]["on"], json!({ "resource": "DB-3" }));
}

#[test]
fn without_a_user_field_the_holder_is_the_assignee() {
    let reservations = Reservations::new(BOOKING);
    reservations.succeeds(&["builtin", "set", "assignment", "on"]);
    let bob = reservations.reserve("DB-3", ("10:00", "12:00"), &["--assignee", "bob"]);
    assert!(bob.status.success(), "{bob:?}");

    let refused = reservations.reserve("DB-3", ("11:00", "13:00"), &["--json"]);

    assert_eq!(exit_code(&refused), Some(3));
    assert_eq!(stderr_json(&refused)["conflicts"][0]["holder"], "bob");
}

#[test]
fn a_window_nobody_holds_is_named_without_a_holder() {
    let reservations = Reservations::new(BOOKING);
    reservations.reserve("DB-3", ("10:00", "12:00"), &[]);

    let refused = reservations.reserve("DB-3", ("11:00", "13:00"), &[]);

    assert_eq!(exit_code(&refused), Some(3));
    assert!(stderr(&refused).starts_with("error: DB-3 is held from "));
}

#[test]
fn other_refusals_still_exit_with_1_and_usage_errors_with_2() {
    let reservations = taken_by_alice();

    let invalid = reservations.reserve("DB-3", ("12:00", "13:00"), &["--set", "nothing=1"]);
    let usage = reservations.run(&["record", "create", "reservation", "--no-such-option"]);

    assert_eq!(exit_code(&invalid), Some(1));
    assert_eq!(exit_code(&usage), Some(2));
}

#[test]
fn changing_a_record_onto_a_taken_window_exits_with_3_too() {
    let reservations = taken_by_alice();
    let other = reservations.reserve("DB-4", ("12:00", "13:00"), &[]);
    assert!(other.status.success(), "{other:?}");

    let refused = reservations.run(&["record", "set", "RSV-2", "--set", "resource=DB-3"]);

    assert_eq!(exit_code(&refused), Some(3));
    assert!(stderr(&refused).contains("held by alice"));
}
