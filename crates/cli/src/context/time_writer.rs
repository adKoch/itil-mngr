//! Times in text output written the way people read them (REQ-003 §6, `kernel::write_time`).

use jiff::Timestamp;
use jiff::tz::TimeZone;
use kernel::{write_time, write_time_utc};

/// Writes a time the way people read it (`18.11.2026 14:30`), in the local zone or, without one, in UTC.
pub struct TimeWriter {
    zone: Option<TimeZone>,
}

impl TimeWriter {
    pub fn local(zone: TimeZone) -> Self {
        Self { zone: Some(zone) }
    }

    pub fn utc() -> Self {
        Self { zone: None }
    }

    pub fn write(&self, moment: Timestamp) -> String {
        match &self.zone {
            Some(zone) => write_time(moment, zone),
            None => write_time_utc(moment),
        }
    }

    /// A stored time for people; a text that is no exact time is given back as stored.
    pub fn write_stored(&self, stored: &str) -> String {
        match stored.parse() {
            Ok(moment) => self.write(moment),
            Err(_) => stored.to_owned(),
        }
    }
}
