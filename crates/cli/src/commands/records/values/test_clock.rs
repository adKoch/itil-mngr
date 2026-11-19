//! The time and zone the reading tests give: Wednesday 2026-11-18 10:15 in Warsaw (09:15 UTC), the zone built from
//! its POSIX rule, so the tests need no zoneinfo files and no clock.

use jiff::Timestamp;
use jiff::tz::TimeZone;
use kernel::LocalNow;

pub fn warsaw_morning() -> LocalNow {
    LocalNow {
        now: "2026-11-18T09:15:00Z"
            .parse::<Timestamp>()
            .expect("the test time is RFC 3339"),
        zone: TimeZone::posix("CET-1CEST,M3.5.0,M10.5.0/3").expect("the Warsaw rule is POSIX"),
    }
}
