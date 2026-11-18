//! Helpers of the 0.3 binary tests: a generic exclusive-window trait and type, and the fixed clock.
#![allow(dead_code)]

#[path = "../v02_support/mod.rs"]
mod v02;
pub use v02::{Itil, Run};

pub const WARSAW: &str = "CET-1CEST,M3.5.0,M10.5.0/3";

pub const SLOT: &str = r#"
key = "slot"
name = "Slot"
[[fields]]
name = "resource"
kind = "text"
[[fields]]
name = "starts"
kind = "datetime"
[[fields]]
name = "ends"
kind = "datetime"
[exclusive]
on = ["resource"]
start = "starts"
end = "ends"
"#;

pub const BOOKING: &str = r#"
key = "booking"
name = "Booking"
prefix = "BKG"
trait_keys = ["slot"]
[workflow]
states = ["open", "done", "cancelled"]
transitions = [
  { from = "open", to = "done" },
  { from = "open", to = "cancelled" },
  { from = "cancelled", to = "open" },
]
[workflow.categories]
open = "new"
done = "done"
cancelled = "cancelled"
"#;

pub fn with_slots() -> Itil {
    let itil = Itil::empty();
    let slot = itil.file("slot.toml", SLOT);
    itil.ok(&["trait", "add", &slot]);
    let booking = itil.file("booking.toml", BOOKING);
    itil.ok(&["type", "add", &booking]);
    itil
}

/// A booking of `resource` from `from` to `to`, given as HH:MM on 2026-11-18 (UTC).
pub fn book(itil: &Itil, resource: &str, from: &str, to: &str) -> Run {
    let (starts, ends) = (format!("2026-11-18T{from}Z"), format!("2026-11-18T{to}Z"));
    let sets = [("resource", resource), ("starts", &starts), ("ends", &ends)];
    plain_create(itil, "booking", &sets)
}

/// The key a successful run printed.
pub fn key_of(run: &Run) -> String {
    assert_eq!(run.code, 0, "{}", run.stderr);
    run.stdout.trim().to_string()
}

pub fn at(itil: &Itil, arguments: &[&str]) -> Run {
    let mut command = vec!["--db"];
    let db = itil.db.display().to_string();
    command.push(&db);
    command.extend_from_slice(arguments);
    let output = assert_cmd::Command::cargo_bin("itil")
        .unwrap()
        .env("HOME", itil.folder.path())
        .env("ITIL_NOW", "2026-11-18T09:15:00Z")
        .env("TZ", WARSAW)
        .env_remove("ITIL_DB")
        .args(&command)
        .output()
        .unwrap();
    Run {
        code: output.status.code().unwrap(),
        stdout: String::from_utf8(output.stdout).unwrap(),
        stderr: String::from_utf8(output.stderr).unwrap(),
    }
}

fn create_words(type_key: &str, sets: &[(&str, &str)]) -> Vec<String> {
    let mut words: Vec<String> = ["record", "create", type_key, "--title", "t"]
        .map(String::from)
        .into();
    for (name, value) in sets {
        words.push("--set".into());
        words.push(format!("{name}={value}"));
    }
    words
}

/// `record create <type> --set name=value ...` with the fixed clock and zone of `at`.
pub fn at_create(itil: &Itil, type_key: &str, sets: &[(&str, &str)]) -> Run {
    let words = create_words(type_key, sets);
    at(itil, &words.iter().map(String::as_str).collect::<Vec<_>>())
}

/// The same with the real clock.
pub fn plain_create(itil: &Itil, type_key: &str, sets: &[(&str, &str)]) -> Run {
    let words = create_words(type_key, sets);
    itil.run(&words.iter().map(String::as_str).collect::<Vec<_>>())
}

/// The keys of a `--json record list` run.
pub fn listed_keys(run: &Run) -> Vec<String> {
    let json = run.json();
    let records = json.as_array().expect("an array");
    let key = |record: &serde_json::Value| record["key"].as_str().unwrap().to_string();
    records.iter().map(key).collect()
}
/// An RFC 3339 time `offset_seconds` from the real clock.
pub fn stamp(offset_seconds: i64) -> String {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap();
    jiff::Timestamp::from_second(now.as_secs() as i64 + offset_seconds)
        .unwrap()
        .to_string()
}
