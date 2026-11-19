//! TSK-055: `itil reserve` makes a reservation record held by me for a window; a taken window exits with 3
//! (REQ-003 §2.4).

mod reservations_support;

use reservations_support::{IN_AN_HOUR, IN_TWO_HOURS, Itil, NOW, text};
use serde_json::json;

#[test]
fn reserve_prints_the_new_key_of_a_reservation_held_by_me_from_now() {
    let itil = Itil::with_resource();

    let output = itil.as_user("adam", NOW, &["reserve", "RES-1", "--for", "2h"]);

    assert!(output.status.success(), "{output:?}");
    assert_eq!(text(&output.stdout), "RSV-1\n");
    let reservation = itil.record("RSV-1");
    assert_eq!(reservation["state"], json!("open"));
    let expected =
        json!({"resource": "RES-1", "holder": "adam", "start": NOW, "end": IN_TWO_HOURS});
    assert_eq!(reservation["fields"], expected);
}

#[test]
fn a_taken_window_exits_with_3_naming_the_holder_the_end_and_the_reservation() {
    let itil = Itil::with_resource();
    let held = itil.reserve("alice", NOW, &["--until", "today 14:30"]);

    let output = itil.as_user(
        "adam",
        NOW,
        &[
            "reserve",
            "RES-1",
            "--from",
            "now",
            "--until",
            "today 13:00",
        ],
    );

    assert_eq!(output.status.code(), Some(3), "{output:?}");
    let error = text(&output.stderr);
    let named =
        format!("RES-1 is held by alice from 18.11.2026 09:15 until 18.11.2026 14:30 ({held})");
    assert!(error.contains(&named), "{error}");
}

#[test]
fn reserve_without_for_or_until_is_a_usage_error_naming_both() {
    let itil = Itil::with_resource();

    let output = itil.as_user("adam", NOW, &["reserve", "RES-1"]);

    assert_eq!(output.status.code(), Some(2), "{output:?}");
    let error = text(&output.stderr);
    assert!(
        error.contains("--for") && error.contains("--until"),
        "{error}"
    );
}

#[test]
fn a_reservation_that_ended_but_was_never_released_does_not_block() {
    let itil = Itil::with_resource();
    let ended = itil.reserve("alice", NOW, &["--from", "-2h", "--for", "1h"]);

    let output = itil.as_user("adam", NOW, &["reserve", "RES-1", "--for", "1h"]);

    assert!(output.status.success(), "{output:?}");
    assert_eq!(itil.record(&ended)["state"], json!("open"));
}

#[test]
fn without_me_reserve_needs_a_holder_and_says_how_to_set_me() {
    let itil = Itil::with_resource();

    let output = itil
        .command(NOW, &["reserve", "RES-1", "--for", "1h"])
        .output()
        .expect("the binary runs");

    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let error = text(&output.stderr);
    assert!(
        error.contains("--holder") && error.contains("itil db set me"),
        "{error}"
    );
}

#[test]
fn a_holder_given_wins_over_me_and_the_purpose_is_kept() {
    let itil = Itil::with_resource();

    let key = itil.reserve(
        "adam",
        NOW,
        &[
            "--holder",
            "ci",
            "--from",
            "+1h",
            "--for",
            "1h",
            "--purpose",
            "nightly",
        ],
    );

    let fields = &itil.record(&key)["fields"];
    assert_eq!(fields["holder"], json!("ci"));
    assert_eq!(fields["start"], json!(IN_AN_HOUR));
    assert_eq!(fields["purpose"], json!("nightly"));
}

#[test]
fn a_resource_no_record_has_is_refused_by_name() {
    let itil = Itil::with_resource();

    let output = itil.as_user("adam", NOW, &["reserve", "RES-9", "--for", "1h"]);

    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(text(&output.stderr).contains("RES-9"), "{output:?}");
}

#[test]
fn an_unreadable_length_is_refused_naming_the_option() {
    let itil = Itil::with_resource();

    let output = itil.as_user("adam", NOW, &["reserve", "RES-1", "--for", "soon"]);

    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(
        text(&output.stderr).contains("--for: cannot read duration \"soon\""),
        "{output:?}"
    );
}
