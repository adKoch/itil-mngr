//! TSK-055: `itil release` ends a reservation now in a done state and `itil extend` moves its end, checked again
//! for conflicts (REQ-003 §2.4).

mod reservations_support;

use reservations_support::{IN_AN_HOUR, IN_TWO_HOURS, Itil, NOW, text};
use serde_json::json;

#[test]
fn a_released_reservation_ends_now_in_a_done_state_and_frees_the_resource() {
    let itil = Itil::with_resource();
    let released = itil.reserve("adam", NOW, &["--for", "2h"]);

    let output = itil.as_user("adam", IN_AN_HOUR, &["release", &released]);

    assert!(output.status.success(), "{output:?}");
    let line = format!("{released} released; it ends at {IN_AN_HOUR}\n");
    assert_eq!(text(&output.stdout), line);
    let reservation = itil.record(&released);
    assert_eq!(reservation["state"], json!("done"));
    assert_eq!(reservation["fields"]["end"], json!(IN_AN_HOUR));
    itil.reserve("alice", IN_AN_HOUR, &["--for", "1h"]);
}

#[test]
fn release_leaves_the_same_history_as_record_set_and_move() {
    let itil = Itil::with_resource();
    let released = itil.reserve("adam", NOW, &["--for", "2h"]);

    itil.as_user("adam", IN_AN_HOUR, &["release", &released]);

    let history = itil.as_user("adam", NOW, &["record", "history", &released]);
    let lines = text(&history.stdout);
    assert!(
        lines.contains(&format!("end: \"{IN_TWO_HOURS}\" -> \"{IN_AN_HOUR}\"")),
        "{lines}"
    );
    assert!(lines.contains("moved open -> done"), "{lines}");
}

#[test]
fn a_reservation_not_yet_started_is_released_keeping_its_window() {
    let itil = Itil::with_resource();
    let later = itil.reserve("adam", NOW, &["--from", "+1h", "--for", "1h"]);

    let output = itil.as_user("adam", NOW, &["release", &later]);

    assert!(output.status.success(), "{output:?}");
    let reservation = itil.record(&later);
    assert_eq!(reservation["state"], json!("done"));
    assert_eq!(reservation["fields"]["end"], json!(IN_TWO_HOURS));
}

#[test]
fn release_refuses_a_record_that_is_no_open_reservation() {
    let itil = Itil::with_resource();
    let released = itil.reserve("adam", NOW, &["--for", "2h"]);
    itil.as_user("adam", NOW, &["release", &released]);

    let again = itil.as_user("adam", NOW, &["release", &released]);
    let resource = itil.as_user("adam", NOW, &["release", "RES-1"]);

    assert_eq!(again.status.code(), Some(1), "{again:?}");
    let refused = format!("{released} is done; only an open reservation can be released");
    assert!(text(&again.stderr).contains(&refused), "{again:?}");
    assert_eq!(resource.status.code(), Some(1), "{resource:?}");
    assert!(
        text(&resource.stderr).contains("RES-1 is not a reservation"),
        "{resource:?}"
    );
}

#[test]
fn extend_adds_the_length_to_the_end_or_sets_the_end_given() {
    let itil = Itil::with_resource();
    let key = itil.reserve("adam", NOW, &["--for", "1h"]);

    let longer = itil.as_user("adam", NOW, &["extend", &key, "--for", "1h"]);
    assert_eq!(
        text(&longer.stdout),
        format!("{key} ends at {IN_TWO_HOURS}\n")
    );
    let shorter = itil.as_user("adam", NOW, &["extend", &key, "--until", "+1h"]);

    assert!(shorter.status.success(), "{shorter:?}");
    assert_eq!(itil.record(&key)["fields"]["end"], json!(IN_AN_HOUR));
}

#[test]
fn extending_into_a_held_window_exits_with_3_and_keeps_the_end() {
    let itil = Itil::with_resource();
    let key = itil.reserve("adam", NOW, &["--for", "1h"]);
    let next = itil.reserve("alice", NOW, &["--from", "+1h", "--for", "1h"]);

    let output = itil.as_user("adam", NOW, &["extend", &key, "--for", "1h"]);

    assert_eq!(output.status.code(), Some(3), "{output:?}");
    assert!(text(&output.stderr).contains("held by alice"), "{output:?}");
    assert!(
        text(&output.stderr).contains(&format!("({next})")),
        "{output:?}"
    );
    assert_eq!(itil.record(&key)["fields"]["end"], json!(IN_AN_HOUR));
}

#[test]
fn extend_without_for_or_until_is_a_usage_error() {
    let itil = Itil::with_resource();
    let key = itil.reserve("adam", NOW, &["--for", "1h"]);

    let output = itil.as_user("adam", NOW, &["extend", &key]);

    assert_eq!(output.status.code(), Some(2), "{output:?}");
}
