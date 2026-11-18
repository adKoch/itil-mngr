//! Times and lengths as people type them (REQ-003 §2.2): `now`, `+2h`, `today 14:00`, `tomorrow`, ISO 8601, and
//! `2h`, `90m`; and the form times are written in for people, `18.11.2026 14:30` (REQ-003 §6.4). Which time `now`
//! is, and the local time zone, are given by the caller: the kernel reads no clock and no time zone (ADR-008).

mod dotted;
mod error;

#[cfg(test)]
mod tests;

use jiff::civil::{Date, DateTime, Time};
use jiff::tz::TimeZone;
use jiff::{SignedDuration, Span, SpanRelativeTo, Timestamp};

pub use error::TimeInputError;

/// When and where the input is read: what `now`, `today` and a time without an offset mean.
#[derive(Debug, Clone)]
pub struct LocalNow {
    pub now: Timestamp,
    pub zone: TimeZone,
}

/// The exact time the input names: `now`; an offset from now (`+2h`, `-30m`, `+1d`, a day being 24 hours, as in
/// views); `today` or `tomorrow`, at the start of the day or at `HH:MM`; or ISO 8601, with an offset or else in the
/// local time zone; or as written for people (`18.11.2026 14:30`, followed by `UTC` or an offset, or else local).
pub fn read_time(input: &str, local: &LocalNow) -> Result<Timestamp, TimeInputError> {
    time_named(input.trim(), local).ok_or_else(|| TimeInputError::UnreadableTime {
        input: input.to_owned(),
    })
}

/// The length the input names: a span of weeks, days (24 hours each), hours, minutes and seconds (`2h`, `90m`,
/// `1d`, `PT2H`); a negative length is refused.
pub fn read_duration(input: &str) -> Result<SignedDuration, TimeInputError> {
    offset_of(input.trim())
        .filter(|length| !length.is_negative())
        .ok_or_else(|| TimeInputError::UnreadableDuration {
            input: input.to_owned(),
        })
}

fn time_named(text: &str, local: &LocalNow) -> Option<Timestamp> {
    if text.eq_ignore_ascii_case("now") {
        return Some(local.now);
    }
    if let Some(offset) = offset_of(text) {
        return local.now.checked_add(offset).ok();
    }
    day_word_time(text, local)
        .or_else(|| exact_time(text, &local.zone))
        .or_else(|| dotted::dotted_time(text, &local.zone))
}

/// The span the text says, friendly (`-24h`) or ISO 8601 (`-P1D`), counted the way `query/relative.rs` counts a
/// view's offset from now; months and years have no fixed length, so they are not read.
fn offset_of(text: &str) -> Option<SignedDuration> {
    let span: Span = text.parse().ok()?;
    span.to_duration(SpanRelativeTo::days_are_24_hours()).ok()
}

/// `today` or `tomorrow`, alone (the start of that day) or followed by `HH:MM`, in the local time zone.
fn day_word_time(text: &str, local: &LocalNow) -> Option<Timestamp> {
    let (word, time_of_day) = match text.split_once(char::is_whitespace) {
        Some((word, rest)) => (word, Some(rest.trim_start())),
        None => (text, None),
    };
    let today = local.now.to_zoned(local.zone.clone()).date();
    let day = day_named(word, today)?;
    match time_of_day {
        None => start_of(day, &local.zone),
        Some(clock) => time_on(day, clock, &local.zone),
    }
}

fn day_named(word: &str, today: Date) -> Option<Date> {
    if word.eq_ignore_ascii_case("today") {
        Some(today)
    } else if word.eq_ignore_ascii_case("tomorrow") {
        today.tomorrow().ok()
    } else {
        None
    }
}

/// The first moment of the day in the zone; on a day that starts in a daylight-saving gap, the end of the gap.
fn start_of(day: Date, zone: &TimeZone) -> Option<Timestamp> {
    let start = day.to_zoned(zone.clone()).ok()?;
    Some(start.timestamp())
}

/// The day at `HH:MM` local time; a time skipped by a daylight-saving change is read as the one after the gap.
fn time_on(day: Date, clock: &str, zone: &TimeZone) -> Option<Timestamp> {
    let time: Time = clock.parse().ok()?;
    local_timestamp(day.to_datetime(time), zone)
}

/// ISO 8601: an instant with an offset (`2026-11-20T08:00Z`), else a local date and time, or a date's start.
fn exact_time(text: &str, zone: &TimeZone) -> Option<Timestamp> {
    if names_a_zone(text) {
        return None;
    }
    if let Ok(moment) = text.parse::<Timestamp>() {
        return Some(moment);
    }
    if let Ok(local) = text.parse::<DateTime>() {
        return local_timestamp(local, zone);
    }
    start_of(text.parse().ok()?, zone)
}

/// Whether the text carries an RFC 9557 annotation (`[America/New_York]`). jiff's parsers drop it, and the kernel
/// has no zone database to honour it, so it is refused rather than read in another zone than the one named.
fn names_a_zone(text: &str) -> bool {
    text.contains('[')
}

fn local_timestamp(local: DateTime, zone: &TimeZone) -> Option<Timestamp> {
    let moment = local.to_zoned(zone.clone()).ok()?;
    Some(moment.timestamp())
}
