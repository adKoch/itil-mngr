use jiff::tz::TimeZone;
use jiff::{SignedDuration, Timestamp};

use super::{write_time, write_time_utc};
use crate::{LocalNow, read_time};

/// Europe/Warsaw's rule, given as POSIX text: the kernel reads no time zone database.
const WARSAW: &str = "CET-1CEST,M3.5.0,M10.5.0/3";

fn warsaw() -> TimeZone {
    TimeZone::posix(WARSAW).unwrap()
}

fn in_warsaw(moment: &str) -> String {
    write_time(moment.parse().unwrap(), &warsaw())
}

fn in_utc(moment: &str) -> String {
    write_time_utc(moment.parse().unwrap())
}

#[test]
fn a_time_is_written_for_people_leaving_out_zero_seconds_and_midnight() {
    assert_eq!(in_warsaw("2026-11-18T13:30:15Z"), "18.11.2026 14:30:15");
    assert_eq!(in_warsaw("2026-11-18T13:30:00Z"), "18.11.2026 14:30");
    assert_eq!(in_warsaw("2026-11-18T13:00:00Z"), "18.11.2026 14:00");
    assert_eq!(in_warsaw("2026-11-17T23:00:00Z"), "18.11.2026");
}

#[test]
fn a_time_in_utc_is_marked_as_such() {
    assert_eq!(in_utc("2026-11-18T13:30:00Z"), "18.11.2026 13:30 UTC");
    assert_eq!(in_utc("2026-11-18T00:00:00Z"), "18.11.2026 UTC");
}

#[test]
fn fractions_of_a_second_are_left_out() {
    assert_eq!(
        in_warsaw("2026-11-18T13:30:15.320467147Z"),
        "18.11.2026 14:30:15"
    );
    assert_eq!(in_warsaw("2026-11-17T23:00:00.5Z"), "18.11.2026");
}

#[test]
fn summer_time_is_written_in_summer_time() {
    assert_eq!(in_warsaw("2026-03-29T01:30:00Z"), "29.03.2026 03:30");
    assert_eq!(in_warsaw("2026-03-28T23:00:00Z"), "29.03.2026");
}

#[test]
fn the_hour_repeated_when_the_clocks_go_back_carries_its_offset() {
    assert_eq!(in_warsaw("2026-10-25T00:30:00Z"), "25.10.2026 02:30 +02:00");
    assert_eq!(in_warsaw("2026-10-25T01:30:00Z"), "25.10.2026 02:30 +01:00");
    assert_eq!(in_warsaw("2026-10-25T02:30:00Z"), "25.10.2026 03:30");
}

#[test]
fn every_whole_second_written_reads_back_as_the_same_instant() {
    let local = LocalNow {
        now: "2026-11-18T09:15:00Z".parse().unwrap(),
        zone: warsaw(),
    };
    for moment in moments_around_the_clock_changes() {
        let written = write_time(moment, &local.zone);
        assert_eq!(read_time(&written, &local), Ok(moment), "{written}");
        let written_utc = write_time_utc(moment);
        assert_eq!(read_time(&written_utc, &local), Ok(moment), "{written_utc}");
    }
}

/// Every 61 seconds over both daylight-saving change days in Warsaw from midnight, hitting whole minutes and hours.
fn moments_around_the_clock_changes() -> Vec<Timestamp> {
    let step = SignedDuration::from_secs(61);
    ["2026-03-28T23:00:00Z", "2026-10-24T22:00:00Z"]
        .into_iter()
        .flat_map(|start| {
            let start: Timestamp = start.parse().unwrap();
            (0..2 * 1440).map(move |count| start + step * count)
        })
        .collect()
}
