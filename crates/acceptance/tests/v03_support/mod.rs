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

pub const NOW: &str = "2026-11-18T09:15:00Z";

/// The binary in Warsaw with `ITIL_NOW` fixed and `ITIL_USER=adam`; `env` adds variables (an empty value
/// removes one); `spec` is the arguments joined by `|` so a value may hold spaces.
pub fn cli(itil: &Itil, env: &[(&str, &str)], spec: &str) -> Run {
    let db = itil.db.display().to_string();
    let mut command = assert_cmd::Command::cargo_bin("itil").unwrap();
    command.env("HOME", itil.folder.path()).env("TZ", WARSAW);
    command.env("ITIL_NOW", NOW).env("ITIL_USER", "adam");
    command.env_remove("ITIL_DB").env_remove("ITIL_UTC");
    for (name, value) in env {
        match value.is_empty() {
            true => command.env_remove(name),
            false => command.env(name, value),
        };
    }
    let output = command.args(["--db", &db]).args(spec.split('|')).output();
    let output = output.unwrap();
    Run {
        code: output.status.code().unwrap(),
        stdout: String::from_utf8(output.stdout).unwrap(),
        stderr: String::from_utf8(output.stderr).unwrap(),
    }
}

/// `cli` that must exit 0.
pub fn cli_ok(itil: &Itil, env: &[(&str, &str)], spec: &str) -> Run {
    let run = cli(itil, env, spec);
    assert_eq!(run.code, 0, "{spec}: {}", run.stderr);
    run
}

pub fn line_with<'a>(text: &'a str, start: &str) -> &'a str {
    let line = text.lines().find(|l| l.starts_with(start));
    line.unwrap_or_else(|| panic!("{start} in {text}"))
}

pub fn warsaw_zone() -> jiff::tz::TimeZone {
    jiff::tz::TimeZone::posix(WARSAW).unwrap()
}

/// A reservation of RES-1 (created first) held by `holder` from `start` to `end`.
pub fn reserved(itil: &Itil, holder: &str, start: &str, end: &str) {
    cli_ok(itil, &[], "record|create|resource|--title|db");
    let base = "record|create|reservation|--title|r|--set|resource=RES-1";
    let times = format!("--set|start={start}|--set|end={end}|--set|holder={holder}");
    cli_ok(itil, &[], &format!("{base}|{times}"));
}
