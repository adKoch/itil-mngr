//! Times relative to now (REQ-002 §2.6): a saved query says `{"now": "-24h"}`, and which time that is is known only
//! when it runs.

use jiff::{Span, SpanRelativeTo, Timestamp};
use serde_json::Value;

/// The key of a time relative to now: `{"now": "-24h"}`, `{"now": "7d"}`, `{"now": "0s"}`.
const NOW: &str = "now";

/// Whether the value says a time relative to now: an object with the key `now`.
pub(super) fn is_relative(value: &Value) -> bool {
    value
        .as_object()
        .is_some_and(|object| object.contains_key(NOW))
}

/// The time the value says, as RFC 3339 text, counted from `now`; `None` when it cannot be read: another key beside
/// `now`, an offset that is no span of weeks, days (24 hours each), hours, minutes and seconds (`-24h`, `7d`,
/// `P1D`), or a time outside the range jiff knows.
pub(super) fn time_relative_to(value: &Value, now: Timestamp) -> Option<String> {
    let object = value.as_object()?;
    if object.len() != 1 {
        return None;
    }
    let offset: Span = object.get(NOW)?.as_str()?.parse().ok()?;
    let duration = offset
        .to_duration(SpanRelativeTo::days_are_24_hours())
        .ok()?;
    let moment = now.checked_add(duration).ok()?;
    Some(moment.to_string())
}

#[cfg(test)]
mod tests;
