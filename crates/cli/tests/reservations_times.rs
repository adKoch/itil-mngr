//! TSK-061: a conflict and the lines of `reserve`, `release` and `extend` print their times for people, in the
//! local zone or with `--utc` in UTC; `--json` keeps the stored times (REQ-003 §6.2).

mod reservations_support;

use std::process::Output;

use reservations_support::{Itil, NOW, WARSAW, text};
use serde_json::{Value, json};

/// Alice holds RES-1 from 09:00 to 13:30 UTC (RSV-1).
fn held_by_alice() -> Itil {
    let itil = Itil::with_resource();
    let window = [
        "--from",
        "2026-11-18T09:00:00Z",
        "--until",
        "2026-11-18T13:30:00Z",
    ];
    assert_eq!(itil.reserve("alice", NOW, &window), "RSV-1");
    itil
}

/// Runs `itil` as bob at 09:15 UTC in Europe/Warsaw.
fn in_warsaw(itil: &Itil, arguments: &[&str]) -> Output {
    let mut command = itil.command(NOW, arguments);
    command.env("TZ", WARSAW).env("ITIL_USER", "bob");
    command.output().expect("the binary runs")
}

#[test]
fn a_taken_window_names_its_times_in_the_local_zone() {
    let itil = held_by_alice();

    let refused = in_warsaw(&itil, &["reserve", "RES-1", "--for", "1h"]);

    assert_eq!(refused.status.code(), Some(3), "{refused:?}");
    assert_eq!(
        text(&refused.stderr),
        "error: RES-1 is held by alice from 18.11.2026 10:00 until 18.11.2026 14:30 (RSV-1)\n"
    );
}

#[test]
fn extend_and_release_print_the_end_in_the_local_zone() {
    let itil = held_by_alice();

    let extended = in_warsaw(&itil, &["extend", "RSV-1", "--for", "1h"]);
    let released = in_warsaw(&itil, &["release", "RSV-1"]);

    assert_eq!(text(&extended.stdout), "RSV-1 ends at 18.11.2026 15:30\n");
    assert_eq!(
        text(&released.stdout),
        "RSV-1 released; it ends at 18.11.2026 10:15\n"
    );
}

#[test]
fn with_utc_the_times_are_written_in_utc() {
    let itil = held_by_alice();

    let refused = in_warsaw(&itil, &["--utc", "reserve", "RES-1", "--for", "1h"]);
    let extended = in_warsaw(&itil, &["--utc", "extend", "RSV-1", "--for", "1h"]);

    let expected =
        "RES-1 is held by alice from 18.11.2026 09:00 UTC until 18.11.2026 13:30 UTC (RSV-1)";
    assert!(text(&refused.stderr).contains(expected), "{refused:?}");
    assert_eq!(
        text(&extended.stdout),
        "RSV-1 ends at 18.11.2026 14:30 UTC\n"
    );
}

#[test]
fn json_keeps_the_stored_times() {
    let itil = held_by_alice();

    let refused = in_warsaw(&itil, &["--json", "reserve", "RES-1", "--for", "1h"]);
    let released = in_warsaw(&itil, &["--json", "release", "RSV-1"]);

    let error: Value = serde_json::from_slice(&refused.stderr).expect("stderr is JSON");
    let named =
        "RES-1 is held by alice from 2026-11-18T09:00:00Z until 2026-11-18T13:30:00Z (RSV-1)";
    assert_eq!(error["problems"], json!([named]));
    assert_eq!(error["conflicts"][0]["end"], json!("2026-11-18T13:30:00Z"));
    let saved: Value = serde_json::from_slice(&released.stdout).expect("stdout is JSON");
    assert_eq!(saved["record"]["fields"]["end"], json!(NOW));
}
