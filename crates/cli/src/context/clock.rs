//! What the environment says about time: `ITIL_NOW` fixes now (for tests), `TZ` and `TZDIR` name the local time
//! zone, `ITIL_UTC` prints times in UTC.

use std::io::Read;
use std::path::{Path, PathBuf};

use jiff::Timestamp;
use jiff::tz::TimeZone;

use crate::failure::Failure;

pub struct ClockSettings {
    fixed_now: Option<String>,
    zone: Option<String>,
    zone_folder: Option<PathBuf>,
    utc: Option<String>,
}

/// Where the system keeps its time zone, and the zone files when `TZDIR` is not set.
const SYSTEM_ZONE: &str = "/etc/localtime";
const SYSTEM_ZONE_FOLDER: &str = "/usr/share/zoneinfo";
/// The most bytes of a zone file read; TZif files are a few KB.
const MAX_ZONE_FILE: u64 = 64 * 1024;

impl ClockSettings {
    pub fn from_environment() -> Self {
        Self {
            fixed_now: std::env::var("ITIL_NOW").ok(),
            zone: std::env::var("TZ").ok(),
            zone_folder: std::env::var_os("TZDIR").map(PathBuf::from),
            utc: std::env::var("ITIL_UTC").ok(),
        }
    }

    /// `ITIL_NOW`, an exact time, else the clock; an `ITIL_NOW` that is no exact time is refused.
    pub fn now(&self) -> Result<Timestamp, Failure> {
        match &self.fixed_now {
            Some(text) => fixed_now(text),
            None => Ok(Timestamp::now()),
        }
    }

    /// `ITIL_UTC` set to anything but empty or `0`.
    pub fn utc_requested(&self) -> bool {
        self.utc
            .as_deref()
            .is_some_and(|value| !value.is_empty() && value != "0")
    }

    /// A zone that cannot be read is passed over, down to UTC, so no command fails for want of a zone.
    pub fn local_zone(&self) -> TimeZone {
        self.zone_of_tz()
            .or_else(|| zone_from_file("Local", Path::new(SYSTEM_ZONE)))
            .unwrap_or(TimeZone::UTC)
    }

    /// `TZ`: a zone name looked up under `TZDIR` (or a zone file's path), else a POSIX rule
    /// (`CET-1CEST,M3.5.0,M10.5.0/3`); a leading `:` is dropped and an empty value is UTC, as for the C library.
    fn zone_of_tz(&self) -> Option<TimeZone> {
        let given = self.zone.as_deref()?;
        let name = given.strip_prefix(':').unwrap_or(given);
        if name.is_empty() {
            return Some(TimeZone::UTC);
        }
        let folder = self.zone_folder.as_deref();
        let folder = folder.unwrap_or(Path::new(SYSTEM_ZONE_FOLDER));
        zone_from_file(name, &folder.join(name)).or_else(|| TimeZone::posix(name).ok())
    }
}

fn fixed_now(text: &str) -> Result<Timestamp, Failure> {
    text.parse().map_err(|_| {
        let message =
            format!("ITIL_NOW \"{text}\" is not an exact time such as 2026-11-18T09:15:00Z");
        Failure::rejected(message, Vec::new())
    })
}

/// The zone in a TZif file; `None` when it cannot be read. Only a regular file is read, and at most
/// `MAX_ZONE_FILE` bytes, so `TZ=/dev/stdin` or `/dev/zero` cannot block the command or fill the memory.
fn zone_from_file(name: &str, path: &Path) -> Option<TimeZone> {
    if !std::fs::metadata(path).ok()?.is_file() {
        return None;
    }
    let mut contents = Vec::new();
    let file = std::fs::File::open(path).ok()?;
    file.take(MAX_ZONE_FILE).read_to_end(&mut contents).ok()?;
    TimeZone::tzif(name, &contents).ok()
}
