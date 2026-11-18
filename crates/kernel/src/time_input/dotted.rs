//! The form times are written in for people (`time_display`): `18.11.2026`, `18.11.2026 14:30`,
//! `18.11.2026 14:30:15`, each optionally followed by `UTC` or an offset (`+01:00`).

use jiff::Timestamp;
use jiff::civil::{Date, Time};
use jiff::tz::TimeZone;

use super::{start_of, time_on};

/// The instant the text names: in the zone, or at the `UTC` or offset that follows it.
pub(super) fn dotted_time(text: &str, zone: &TimeZone) -> Option<Timestamp> {
    let mut words: Vec<&str> = text.split_whitespace().collect();
    let offset = words.last().copied().and_then(offset_named);
    if offset.is_some() {
        words.pop();
    }
    let (day, clock) = match words.as_slice() {
        [day] => (*day, None),
        [day, clock] => (*day, Some(*clock)),
        _ => return None,
    };
    let day = Date::strptime("%d.%m.%Y", day).ok()?;
    match (clock, offset) {
        (None, None) => start_of(day, zone),
        (Some(clock), None) => time_on(day, clock, zone),
        (clock, Some(offset)) => at_offset(day, clock, offset),
    }
}

/// The ISO 8601 offset a trailing word names: `UTC` is `Z`; a signed word is checked when the instant is read.
fn offset_named(word: &str) -> Option<&str> {
    if word.eq_ignore_ascii_case("UTC") {
        Some("Z")
    } else if word.starts_with(['+', '-']) {
        Some(word)
    } else {
        None
    }
}

fn at_offset(day: Date, clock: Option<&str>, offset: &str) -> Option<Timestamp> {
    let time: Time = match clock {
        Some(clock) => clock.parse().ok()?,
        None => Time::midnight(),
    };
    format!("{day}T{time}{offset}").parse().ok()
}
