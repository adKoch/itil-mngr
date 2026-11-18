use jiff::tz::TimeZone;
use jiff::{SignedDuration, Timestamp};

use super::{LocalNow, TimeInputError, read_duration, read_time};

/// Europe/Warsaw's rule, given as POSIX text: the kernel reads no time zone database.
const WARSAW: &str = "CET-1CEST,M3.5.0,M10.5.0/3";

/// Warsaw, at the given instant.
fn warsaw_at(now: &str) -> LocalNow {
    LocalNow {
        now: now.parse().unwrap(),
        zone: TimeZone::posix(WARSAW).unwrap(),
    }
}

/// 2026-11-18 10:15 in Warsaw (winter time, UTC+1).
fn november_morning() -> LocalNow {
    warsaw_at("2026-11-18T09:15:00Z")
}

fn time(input: &str, local: &LocalNow) -> String {
    read_time(input, local).unwrap().to_string()
}

#[test]
fn now_and_offsets_from_it_are_read() {
    let local = november_morning();

    assert_eq!(time("now", &local), "2026-11-18T09:15:00Z");
    assert_eq!(time("+2h", &local), "2026-11-18T11:15:00Z");
    assert_eq!(time("-30m", &local), "2026-11-18T08:45:00Z");
    assert_eq!(time("+1d", &local), "2026-11-19T09:15:00Z");
}

#[test]
fn today_and_tomorrow_are_local_days() {
    let local = november_morning();

    assert_eq!(time("today 14:00", &local), "2026-11-18T13:00:00Z");
    assert_eq!(time("tomorrow", &local), "2026-11-18T23:00:00Z");
    assert_eq!(time("tomorrow 09:00", &local), "2026-11-19T08:00:00Z");
}

#[test]
fn an_iso_time_with_an_offset_is_that_instant() {
    let local = november_morning();

    assert_eq!(time("2026-11-20T08:00Z", &local), "2026-11-20T08:00:00Z");
    assert_eq!(
        time("2026-11-20T09:00+01:00", &local),
        "2026-11-20T08:00:00Z"
    );
}

#[test]
fn an_iso_time_without_an_offset_is_local() {
    let local = november_morning();

    assert_eq!(time("2026-11-20T09:00", &local), "2026-11-20T08:00:00Z");
    assert_eq!(time("2026-11-20", &local), "2026-11-19T23:00:00Z");
}

#[test]
fn a_time_naming_a_zone_is_refused_as_the_kernel_cannot_read_it() {
    let local = november_morning();

    for input in [
        "2026-11-20T09:00[America/New_York]",
        "2026-11-20T09:00+01:00[America/New_York]",
        "2026-11-20T08:00Z[UTC]",
    ] {
        let refused = TimeInputError::UnreadableTime {
            input: input.to_owned(),
        };
        assert_eq!(read_time(input, &local), Err(refused));
    }
}

#[test]
fn a_bare_hour_after_a_day_word_is_that_hour() {
    let local = november_morning();

    assert_eq!(time("today 14", &local), "2026-11-18T13:00:00Z");
}

#[test]
fn tomorrow_starts_in_summer_time_on_the_day_the_clocks_go_back() {
    let saturday = warsaw_at("2026-10-24T08:00:00Z");

    assert_eq!(time("tomorrow", &saturday), "2026-10-24T22:00:00Z");
    assert_eq!(time("tomorrow 09:00", &saturday), "2026-10-25T08:00:00Z");
    assert_eq!(time("+1d", &saturday), "2026-10-25T08:00:00Z");
}

#[test]
fn a_time_skipped_when_the_clocks_go_forward_is_read_after_the_gap() {
    let sunday = warsaw_at("2026-03-29T10:00:00Z");

    assert_eq!(time("today 02:30", &sunday), "2026-03-29T01:30:00Z");
}

#[test]
fn the_form_written_for_people_is_read_in_the_local_zone() {
    let local = november_morning();

    assert_eq!(time("18.11.2026 14:30", &local), "2026-11-18T13:30:00Z");
    assert_eq!(time("18.11.2026 14:30:15", &local), "2026-11-18T13:30:15Z");
    assert_eq!(time("18.11.2026", &local), "2026-11-17T23:00:00Z");
    assert_eq!(time(" 18.11.2026  14:30 ", &local), "2026-11-18T13:30:00Z");
}

#[test]
fn the_form_written_for_people_with_utc_or_an_offset_is_that_instant() {
    let local = november_morning();

    assert_eq!(time("18.11.2026 13:30 UTC", &local), "2026-11-18T13:30:00Z");
    assert_eq!(time("18.11.2026 utc", &local), "2026-11-18T00:00:00Z");
    assert_eq!(
        time("25.10.2026 02:30 +01:00", &local),
        "2026-10-25T01:30:00Z"
    );
    assert_eq!(
        time("25.10.2026 02:30 +02:00", &local),
        "2026-10-25T00:30:00Z"
    );
}

#[test]
fn a_day_or_clock_that_does_not_exist_is_refused_naming_the_dotted_form() {
    let local = november_morning();

    for input in [
        "31.02.2026",
        "18.11.2026 25:00",
        "18.11.2026 14:30 CET",
        "18.11.2026 14:30 +1h",
        "18.11.2026 14:30 UTC UTC",
    ] {
        assert_refused_naming_the_dotted_form(input, &local);
    }
}

#[test]
fn a_year_not_written_in_four_digits_is_refused_rather_than_given_a_century() {
    let local = november_morning();

    for input in [
        "01.12.26",
        "01.12.026",
        "18.11.-0001",
        "18.11.+2026",
        "18.11.20260",
    ] {
        assert_refused_naming_the_dotted_form(input, &local);
    }
    assert_eq!(time("18.11.0099 UTC", &local), "0099-11-18T00:00:00Z");
}

fn assert_refused_naming_the_dotted_form(input: &str, local: &LocalNow) {
    let message = read_time(input, local).unwrap_err().to_string();
    assert!(message.contains(&format!("\"{input}\"")), "{message}");
    assert!(message.contains("DD.MM.YYYY"), "{message}");
    assert!(message.contains("ISO 8601"), "{message}");
}

#[test]
fn lengths_are_read_with_a_day_of_24_hours() {
    assert_eq!(read_duration("2h"), Ok(SignedDuration::from_hours(2)));
    assert_eq!(read_duration("90m"), Ok(SignedDuration::from_mins(90)));
    assert_eq!(read_duration("1d"), Ok(SignedDuration::from_hours(24)));
}

#[test]
fn unreadable_times_are_refused_naming_the_input_and_the_forms() {
    let local = november_morning();

    for input in ["soon", "+2x", "25:00", "today 25:00", "+1mo", "next week"] {
        let error = read_time(input, &local).unwrap_err();
        let message = error.to_string();
        assert_eq!(
            error,
            TimeInputError::UnreadableTime {
                input: input.to_owned()
            }
        );
        assert!(message.contains(&format!("\"{input}\"")), "{message}");
        assert!(message.contains("now, +2h"), "{message}");
    }
}

#[test]
fn unreadable_and_negative_lengths_are_refused() {
    for input in ["soon", "+2x", "25:00", "-2h", "1y"] {
        let error = read_duration(input).unwrap_err();
        assert_eq!(
            error,
            TimeInputError::UnreadableDuration {
                input: input.to_owned()
            }
        );
        assert!(error.to_string().contains("2h, 90m"), "{error}");
    }
}

#[test]
fn an_offset_past_the_range_of_times_is_refused() {
    let local = LocalNow {
        now: Timestamp::MAX,
        zone: TimeZone::UTC,
    };

    assert!(read_time("+1s", &local).is_err());
}
