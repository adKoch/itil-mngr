//! Times written for people (REQ-003 §6): `18.11.2026 14:30:15` in a given time zone, leaving out zero seconds and,
//! at midnight, the whole time; or in UTC, marked `UTC`. Which zone is given by the caller: the kernel reads no
//! clock and no time zone (ADR-008). `read_time` reads every form written here back (ADR-011).

#[cfg(test)]
mod tests;

use jiff::civil::Time;
use jiff::tz::TimeZone;
use jiff::{Timestamp, Zoned};

/// The time as people in the zone read it: `18.11.2026 14:30:15`, `18.11.2026 14:30`, or `18.11.2026` at midnight;
/// fractions of a second are left out. A local time that happens twice (the hour repeated when the clocks go back)
/// is followed by its offset, `25.10.2026 02:30 +01:00`, so that it reads back as the same instant.
pub fn write_time(moment: Timestamp, zone: &TimeZone) -> String {
    let local = moment.to_zoned(zone.clone());
    let repeated = zone.to_ambiguous_timestamp(local.datetime()).is_ambiguous();
    let offset = repeated.then(|| local.strftime("%:z").to_string());
    written(&local, offset.as_deref())
}

/// The time in UTC, marked as such: `18.11.2026 13:30 UTC`, `18.11.2026 UTC`.
pub fn write_time_utc(moment: Timestamp) -> String {
    written(&moment.to_zoned(TimeZone::UTC), Some("UTC"))
}

fn written(local: &Zoned, marker: Option<&str>) -> String {
    let mut text = local.strftime(form_of(local.time())).to_string();
    if let Some(marker) = marker {
        text.push(' ');
        text.push_str(marker);
    }
    text
}

/// The shortest form that keeps every whole second: the day alone at midnight, no seconds when they are zero.
fn form_of(clock: Time) -> &'static str {
    match (clock.hour(), clock.minute(), clock.second()) {
        (0, 0, 0) => "%d.%m.%Y",
        (_, _, 0) => "%d.%m.%Y %H:%M",
        _ => "%d.%m.%Y %H:%M:%S",
    }
}
