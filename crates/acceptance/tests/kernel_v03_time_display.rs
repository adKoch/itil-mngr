//! TSK-059 through the public kernel interface: times written for people and read back.

use jiff::Timestamp;
use jiff::tz::TimeZone;
use kernel::{LocalNow, read_time, write_time, write_time_utc};

const WARSAW: &str = "CET-1CEST,M3.5.0,M10.5.0/3";

fn warsaw() -> TimeZone {
    TimeZone::posix(WARSAW).unwrap()
}

fn written(stored: &str) -> String {
    write_time(stored.parse().unwrap(), &warsaw())
}

fn read_in(input: &str, zone: TimeZone) -> Result<Timestamp, String> {
    let now = "2026-11-18T09:15:00Z".parse().unwrap();
    read_time(input, &LocalNow { now, zone }).map_err(|e| e.to_string())
}

#[test]
fn written_for_people_in_warsaw_and_in_utc() {
    for (stored, expected) in [
        ("2026-11-18T13:30:15Z", "18.11.2026 14:30:15"),
        ("2026-11-18T13:30:00Z", "18.11.2026 14:30"),
        ("2026-11-18T13:00:00Z", "18.11.2026 14:00"),
        ("2026-11-17T23:00:00Z", "18.11.2026"),
        ("2026-11-18T13:30:15.320467147Z", "18.11.2026 14:30:15"),
        ("2026-07-01T10:00:00.999999999Z", "01.07.2026 12:00"),
    ] {
        assert_eq!(written(stored), expected, "{stored}");
    }
    let utc = |s: &str| write_time_utc(s.parse().unwrap());
    assert_eq!(utc("2026-11-18T13:30:00Z"), "18.11.2026 13:30 UTC");
    assert_eq!(utc("2026-11-18T00:00:00Z"), "18.11.2026 UTC");
    assert_eq!(utc("2026-11-18T13:30:15.9Z"), "18.11.2026 13:30:15 UTC");
}

#[test]
fn read_back_forms_and_refusals() {
    let warsaw = || warsaw();
    for (input, expected) in [
        ("18.11.2026 14:30", "2026-11-18T13:30:00Z"),
        ("18.11.2026 14:30:15", "2026-11-18T13:30:15Z"),
        ("18.11.2026", "2026-11-17T23:00:00Z"),
        ("18.11.2026 13:30 UTC", "2026-11-18T13:30:00Z"),
        ("18.11.2026 UTC", "2026-11-18T00:00:00Z"),
    ] {
        assert_eq!(
            read_in(input, warsaw()).unwrap().to_string(),
            expected,
            "{input}"
        );
    }
    for input in [
        "31.02.2026",
        "18.11.2026 25:00",
        "29.02.2026",
        "18.13.2026",
        "00.01.2026",
    ] {
        let message = read_in(input, warsaw()).unwrap_err();
        assert!(
            message.contains(&format!("\"{input}\"")) && message.contains("DD.MM.YYYY"),
            "{input}: {message}"
        );
    }
}

/// Every 61 seconds over both Warsaw change days (and the days around them) plus a spread of
/// the year: written in the zone and read back in it is the same instant; the same in UTC.
#[test]
fn every_whole_second_time_reads_back_as_the_same_instant() {
    let zone = warsaw();
    let starts = [
        "2026-03-27T00:00:00Z",
        "2026-10-24T00:00:00Z",
        "2027-03-27T00:00:00Z",
    ];
    let mut count = 0;
    for start in starts {
        let first = start.parse::<Timestamp>().unwrap().as_second();
        for second in (first..first + 4 * 86400).step_by(61) {
            let moment = Timestamp::from_second(second).unwrap();
            let text = write_time(moment, &zone);
            assert_eq!(read_in(&text, zone.clone()), Ok(moment), "{text}");
            let text = write_time_utc(moment);
            assert_eq!(read_in(&text, zone.clone()), Ok(moment), "{text}");
            count += 1;
        }
    }
    assert!(count > 5000);
}

#[test]
fn the_repeated_autumn_hour_is_told_apart_and_reads_back() {
    // Warsaw goes back at 01:00Z on 2026-10-25: 02:30 happens at 00:30Z and again at 01:30Z.
    let (first, second) = ("2026-10-25T00:30:00Z", "2026-10-25T01:30:00Z");
    assert_ne!(written(first), written(second));
    for stored in [first, second] {
        let expected: Timestamp = stored.parse().unwrap();
        assert_eq!(
            read_in(&written(stored), warsaw()),
            Ok(expected),
            "{stored}"
        );
    }
}
