//! TSK-051 through the public kernel interface: typed times and lengths, with now and the zone given.

use jiff::tz::TimeZone;
use kernel::{LocalNow, read_duration, read_time};

const WARSAW: &str = "CET-1CEST,M3.5.0,M10.5.0/3";

fn warsaw_at(now: &str) -> LocalNow {
    LocalNow {
        now: now.parse().unwrap(),
        zone: TimeZone::posix(WARSAW).unwrap(),
    }
}

fn read(input: &str, local: &LocalNow) -> String {
    read_time(input, local).unwrap().to_string()
}

#[test]
fn relative_times_and_days_in_warsaw() {
    let local = warsaw_at("2026-11-18T09:15:00Z");
    for (input, expected) in [
        ("now", "2026-11-18T09:15:00Z"),
        ("+2h", "2026-11-18T11:15:00Z"),
        ("-30m", "2026-11-18T08:45:00Z"),
        ("+1d", "2026-11-19T09:15:00Z"),
        ("today 14:00", "2026-11-18T13:00:00Z"),
        ("tomorrow", "2026-11-18T23:00:00Z"),
        ("tomorrow 09:00", "2026-11-19T08:00:00Z"),
        ("2026-11-20T08:00Z", "2026-11-20T08:00:00Z"),
        ("2026-11-20T09:00+01:00", "2026-11-20T08:00:00Z"),
    ] {
        assert_eq!(read(input, &local), expected, "{input}");
    }
}

#[test]
fn days_follow_local_time_across_the_summer_time_change() {
    // Sunday 2026-03-29: Warsaw goes from UTC+1 to UTC+2 at 01:00Z.
    let eve = warsaw_at("2026-03-28T12:00:00Z");
    assert_eq!(read("tomorrow", &eve), "2026-03-28T23:00:00Z");
    assert_eq!(read("tomorrow 09:00", &eve), "2026-03-29T07:00:00Z");
    let day = warsaw_at("2026-03-29T12:00:00Z");
    assert_eq!(read("today", &day), "2026-03-28T23:00:00Z");
    assert_eq!(read("tomorrow", &day), "2026-03-29T22:00:00Z");
    // a plain offset day is 24 hours
    assert_eq!(read("+1d", &eve), "2026-03-29T12:00:00Z");
}

#[test]
fn durations_are_read_and_unreadable_input_names_itself() {
    assert_eq!(read_duration("2h").unwrap().as_secs(), 7200);
    assert_eq!(read_duration("90m").unwrap().as_secs(), 5400);
    assert_eq!(read_duration("1d").unwrap().as_secs(), 86400);
    let local = warsaw_at("2026-11-18T09:15:00Z");
    for input in ["soon", "+2x", "25:00", "tomorrow 25:00", ""] {
        let message = read_time(input, &local).unwrap_err().to_string();
        assert!(
            message.contains(&format!("\"{input}\"")) && message.contains("+2h"),
            "{input}: {message}"
        );
    }
    assert!(read_duration("soon").is_err());
}
