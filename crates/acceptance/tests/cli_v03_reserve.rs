//! TSK-055/058: `itil reserve|release|extend` and the reserved view in plain `itil status`.

mod v03_support;

#[allow(unused_imports)]
use v03_support::*;

/// `itil` with the clock of a typed time fixed to 2026-11-18 09:15Z and a holder.
fn as_user(itil: &Itil, user: &str, arguments: &[&str]) -> Run {
    run_with(itil, user, Some("2026-11-18T09:15:00Z"), arguments)
}

/// The same on the real clock.
fn live(itil: &Itil, user: &str, arguments: &[&str]) -> Run {
    run_with(itil, user, None, arguments)
}

fn run_with(itil: &Itil, user: &str, now: Option<&str>, arguments: &[&str]) -> Run {
    let db = itil.db.display().to_string();
    let mut command = assert_cmd::Command::cargo_bin("itil").unwrap();
    command.env("HOME", itil.folder.path()).env("TZ", WARSAW);
    command.env("ITIL_USER", user).env_remove("ITIL_DB");
    if let Some(now) = now {
        command.env("ITIL_NOW", now);
    }
    let output = command
        .args(["--db", &db])
        .args(arguments)
        .output()
        .unwrap();
    Run {
        code: output.status.code().unwrap(),
        stdout: String::from_utf8(output.stdout).unwrap(),
        stderr: String::from_utf8(output.stderr).unwrap(),
    }
}

fn with_resource() -> Itil {
    let itil = Itil::with_pack();
    itil.ok(&["record", "create", "resource", "--title", "db"]);
    itil
}

fn field(itil: &Itil, key: &str, name: &str) -> String {
    let shown = itil.ok_json(&["record", "show", key]);
    shown["record"]["fields"][name]
        .as_str()
        .unwrap()
        .to_string()
}

#[test]
fn reserve_for_prints_the_key_and_holds_from_now_for_the_length() {
    let itil = with_resource();
    let run = as_user(&itil, "adam", &["reserve", "RES-1", "--for", "2h"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert_eq!(run.stdout.trim(), "RSV-1");
    assert_eq!(field(&itil, "RSV-1", "holder"), "adam");
    assert_eq!(field(&itil, "RSV-1", "start"), "2026-11-18T09:15:00Z");
    assert_eq!(field(&itil, "RSV-1", "end"), "2026-11-18T11:15:00Z");
    let json = as_user(
        &itil,
        "adam",
        &["--json", "reserve", "RES-1", "--from", "+3h", "--for", "1h"],
    );
    assert_eq!(json.code, 0, "{}", json.stderr);
    assert!(json.stdout.contains("RSV-2"), "{}", json.stdout);
}

#[test]
fn a_taken_resource_exits_3_naming_holder_end_and_key() {
    let itil = with_resource();
    let sets = [
        ("resource", "RES-1"),
        ("holder", "alice"),
        ("start", "2026-11-18T08:00:00Z"),
        ("end", "2026-11-18T14:30:00Z"),
    ];
    key_of(&plain_create(&itil, "reservation", &sets));
    let run = as_user(
        &itil,
        "bob",
        &[
            "--utc",
            "reserve",
            "RES-1",
            "--from",
            "now",
            "--until",
            "2026-11-18T13:00Z",
        ],
    );
    assert_eq!(run.code, 3, "{}", run.stderr);
    let held =
        "RES-1 is held by alice from 18.11.2026 08:00 UTC until 18.11.2026 14:30 UTC (RSV-1)";
    assert!(run.stderr.contains(held), "{}", run.stderr);
    assert_eq!(itil.keys(&["--type", "reservation"]).len(), 1);
}

#[test]
fn an_end_is_required_and_both_ends_are_a_usage_error() {
    let itil = with_resource();
    let run = as_user(&itil, "adam", &["reserve", "RES-1"]);
    assert_eq!(run.code, 2, "{}", run.stderr);
    assert!(
        run.stderr.contains("--for") && run.stderr.contains("--until"),
        "{}",
        run.stderr
    );
    let both = as_user(
        &itil,
        "adam",
        &["reserve", "RES-1", "--for", "1h", "--until", "+3h"],
    );
    assert_eq!(both.code, 2, "{}", both.stderr);
    assert!(itil.keys(&["--type", "reservation"]).is_empty());
}

#[test]
fn unreadable_and_backwards_windows_are_refused_with_code_1() {
    let itil = with_resource();
    for words in [
        vec!["reserve", "RES-1", "--until", "soon"],
        vec!["reserve", "RES-1", "--for", "2x"],
        vec!["reserve", "RES-1", "--from", "+5h", "--until", "+4h"],
        vec!["reserve", "RES-9", "--for", "1h"],
    ] {
        let run = as_user(&itil, "adam", &words);
        assert_eq!(run.code, 1, "{words:?}: {}", run.stderr);
    }
    assert!(itil.keys(&["--type", "reservation"]).is_empty());
}

#[test]
fn extend_is_checked_for_conflicts() {
    let itil = with_resource();
    key_of(&as_user(
        &itil,
        "adam",
        &["reserve", "RES-1", "--for", "2h"],
    ));
    let other = as_user(
        &itil,
        "bob",
        &["reserve", "RES-1", "--from", "+3h", "--for", "1h"],
    );
    assert_eq!(other.stdout.trim(), "RSV-2");
    let extend = as_user(&itil, "adam", &["extend", "RSV-1", "--for", "1h"]);
    assert_eq!(extend.code, 0, "{}", extend.stderr);
    assert_eq!(field(&itil, "RSV-1", "end"), "2026-11-18T12:15:00Z");
    let blocked = as_user(&itil, "adam", &["extend", "RSV-1", "--until", "+4h"]);
    assert_eq!(blocked.code, 3, "{}", blocked.stderr);
    assert!(
        blocked.stderr.contains("RSV-2") && blocked.stderr.contains("bob"),
        "{}",
        blocked.stderr
    );
    assert_eq!(field(&itil, "RSV-1", "end"), "2026-11-18T12:15:00Z");

    assert_eq!(as_user(&itil, "adam", &["release", "RES-1"]).code, 1);
}

#[test]
fn an_ended_reservation_never_released_blocks_nothing() {
    let itil = with_resource();
    let old = as_user(
        &itil,
        "alice",
        &["reserve", "RES-1", "--from", "-3h", "--until", "-1h"],
    );
    assert_eq!(old.code, 0, "{}", old.stderr);
    let run = as_user(&itil, "adam", &["reserve", "RES-1", "--for", "1h"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
}

#[test]
fn without_a_holder_reserve_says_how_to_set_one() {
    let itil = with_resource();
    let run = itil.run(&["reserve", "RES-1", "--for", "1h"]);
    assert_eq!(run.code, 1, "{}", run.stderr);
    assert!(
        run.stderr.contains("ITIL_USER") || run.stderr.contains("db set me"),
        "{}",
        run.stderr
    );
}

#[test]
fn release_ends_a_running_reservation_now_on_the_real_clock() {
    let itil = with_resource();
    key_of(&live(&itil, "adam", &["reserve", "RES-1", "--for", "2h"]));
    let before: jiff::Timestamp = stamp(-1).parse().unwrap();
    let release = live(&itil, "adam", &["release", "RSV-1"]);
    assert_eq!(release.code, 0, "{}", release.stderr);
    let end: jiff::Timestamp = field(&itil, "RSV-1", "end").parse().unwrap();
    let limit: jiff::Timestamp = stamp(1).parse().unwrap();
    assert!(end <= limit && end >= before, "ends now: {end} vs {before}");
    assert_eq!(
        itil.ok_json(&["record", "show", "RSV-1"])["record"]["state"],
        "done"
    );
    assert_eq!(
        live(&itil, "bob", &["reserve", "RES-1", "--for", "1h"]).code,
        0
    );
}

fn reserve_in_thread(itil: &Itil, user: &'static str, resource: &'static str) -> i32 {
    let (db, home) = (
        itil.db.display().to_string(),
        itil.folder.path().to_path_buf(),
    );
    let mut command = assert_cmd::Command::cargo_bin("itil").unwrap();
    command
        .env("HOME", home)
        .env("ITIL_USER", user)
        .env_remove("ITIL_DB");
    command.args(["--db", &db, "reserve", resource, "--for", "1h"]);
    command.output().unwrap().status.code().unwrap()
}

#[test]
fn two_reserve_commands_at_once_one_wins_and_other_resources_are_free() {
    for round in 0..10 {
        let itil = with_resource();
        itil.ok(&["record", "create", "resource", "--title", "other"]);
        let (a, b, c) = std::thread::scope(|scope| {
            let first = scope.spawn(|| reserve_in_thread(&itil, "alice", "RES-1"));
            let second = scope.spawn(|| reserve_in_thread(&itil, "bob", "RES-1"));
            let third = scope.spawn(|| reserve_in_thread(&itil, "carol", "RES-2"));
            (
                first.join().unwrap(),
                second.join().unwrap(),
                third.join().unwrap(),
            )
        });
        let mut same = [a, b];
        same.sort();
        assert_eq!((same, c), ([0, 3], 0), "round {round}");
        assert_eq!(
            itil.keys(&["--type", "reservation"]).len(),
            2,
            "round {round}"
        );
    }
}
