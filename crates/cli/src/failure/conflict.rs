//! An exclusive-window conflict as the owner and scripts see it (REQ-003 §2.1): each open record in the way, what
//! it holds, who holds it and until when, so "taken" reads apart from "wrong input".

use serde_json::{Value, json};
use storage::HeldWindow;

use crate::context::TimeWriter;

/// The heading of a conflict in `--json`; the lines name the records.
pub const SUMMARY: &str = "the window overlaps open records with the same key";

/// One line per open record in the way, its times for people (REQ-003 §6):
/// `DB-3 is held by alice from 18.11.2026 10:00 until 18.11.2026 14:30 (RSV-5)`.
pub fn lines(held: &[HeldWindow], times: &TimeWriter) -> Vec<String> {
    let for_people = |stored: &str| times.write_stored(stored);
    held.iter()
        .map(|window| line(window, &for_people))
        .collect()
}

/// The same lines with the times as stored (`2026-11-18T10:00:00Z`), for the `problems` of `--json`.
pub fn stored_lines(held: &[HeldWindow]) -> Vec<String> {
    let as_stored = |stored: &str| stored.to_owned();
    held.iter().map(|window| line(window, &as_stored)).collect()
}

/// Each open record in the way with what it holds, its holder (null for none) and its window.
pub fn listed(held: &[HeldWindow]) -> Value {
    held.iter().map(entry).collect()
}

fn line(window: &HeldWindow, write_time: &dyn Fn(&str) -> String) -> String {
    let holder = window
        .holder
        .as_ref()
        .map(|holder| format!(" by {holder}"))
        .unwrap_or_default();
    format!(
        "{} is held{holder} from {} until {} ({})",
        what_is_held(window),
        write_time(&window.start),
        write_time(&window.end),
        window.key
    )
}

/// The key values as text, strings without quotes: `DB-3`, or `DB-3, rack 2` for a rule on two fields.
fn what_is_held(window: &HeldWindow) -> String {
    let texts: Vec<String> = window.on.values().map(text_of).collect();
    texts.join(", ")
}

fn text_of(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        other => other.to_string(),
    }
}

fn entry(window: &HeldWindow) -> Value {
    json!({
        "key": window.key,
        "holder": window.holder,
        "start": window.start,
        "end": window.end,
        "trait": window.trait_key,
        "on": window.on,
    })
}
