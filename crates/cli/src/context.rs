use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

use jiff::Timestamp;
use jiff::tz::TimeZone;
use kernel::{LocalNow, write_time, write_time_utc};
use storage::{Database, Environment, resolve_database_path};

use crate::failure::Failure;
use crate::pack::{Contents, create_database};
use crate::report::Report;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Format {
    Human,
    Json,
}

/// What the global options say about the database and the output.
pub struct GlobalOptions {
    pub explicit_path: Option<PathBuf>,
    pub format: Format,
    /// `--utc`: times print in UTC, not in the local zone.
    pub utc: bool,
}

/// A database file that is open, with the path it was found at.
pub struct OpenDatabase {
    pub path: PathBuf,
    pub database: Database,
}

/// Where the user who runs the command was named.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MeSource {
    Environment,
    Database,
}

/// The user who runs the command, and where that was said.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Me {
    pub user: String,
    pub source: MeSource,
}

impl Me {
    fn new(user: &str, source: MeSource) -> Self {
        Self {
            user: user.to_owned(),
            source,
        }
    }
}

/// What every command shares: where the database is, how to print, and the clock.
pub struct Context {
    options: GlobalOptions,
    environment: Environment,
    itil_user: Option<String>,
    clock: ClockSettings,
}

/// What the environment says about the time a typed time is read at: `ITIL_NOW` fixes now (for tests), `TZ` and
/// `TZDIR` name the local time zone; `ITIL_UTC` prints times in UTC.
struct ClockSettings {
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

impl Context {
    pub fn new(options: GlobalOptions) -> Self {
        Self {
            options,
            environment: Environment::from_process(),
            itil_user: std::env::var("ITIL_USER").ok(),
            clock: ClockSettings {
                fixed_now: std::env::var("ITIL_NOW").ok(),
                zone: std::env::var("TZ").ok(),
                zone_folder: std::env::var_os("TZDIR").map(PathBuf::from),
                utc: std::env::var("ITIL_UTC").ok(),
            },
        }
    }

    /// Finds the file and opens it; a missing file is created with the ITIL pack first (REQ-001 §2.7).
    /// A file that exists is only migrated: no trait or type is added to it.
    pub fn open_database(&self) -> Result<OpenDatabase, Failure> {
        let path = self.database_path()?;
        if !path.exists() {
            create_database(&path, Contents::ItilPack, &self.now())?;
        }
        let database = Database::open(&path)?;
        Ok(OpenDatabase { path, database })
    }

    /// Where the database file is: `--db`, `ITIL_DB`, then the default path (ADR-009).
    pub fn database_path(&self) -> Result<PathBuf, Failure> {
        let explicit = self.options.explicit_path.as_deref();
        Ok(resolve_database_path(explicit, &self.environment)?)
    }

    /// Who runs the command: `ITIL_USER`, then the database's `me` setting (REQ-002 §2.5). A blank value counts as
    /// unset. Me need not name a known user: it is only compared with the values records hold.
    pub fn me(&self, database: &Database) -> Result<Option<Me>, Failure> {
        if let Some(user) = self.me_from_environment() {
            return Ok(Some(Me::new(user, MeSource::Environment)));
        }
        let stored = database.settings()?.me;
        let user = stored.filter(|user| !user.trim().is_empty());
        Ok(user.map(|user| Me::new(&user, MeSource::Database)))
    }

    /// `ITIL_USER` when it is set and not blank.
    pub fn me_from_environment(&self) -> Option<&str> {
        self.itil_user
            .as_deref()
            .filter(|user| !user.trim().is_empty())
    }

    /// The time handed to the kernel; the kernel never reads the clock (ADR-008).
    pub fn now(&self) -> String {
        jiff::Timestamp::now().to_string()
    }

    /// The time and zone a typed time (`+2h`, `today 14:00`) is read at (REQ-003 §2.2): `ITIL_NOW`, an exact time,
    /// else the clock; the local time zone from `TZ`, else `/etc/localtime`, else UTC. Only typed times use it;
    /// what is stored as created or updated stays `now()`.
    pub fn local_now(&self) -> Result<LocalNow, Failure> {
        let now = match &self.clock.fixed_now {
            Some(text) => fixed_now(text)?,
            None => Timestamp::now(),
        };
        Ok(LocalNow {
            now,
            zone: self.clock.local_zone(),
        })
    }

    /// How times print for people (REQ-003 §6): in the local zone, or in UTC with `--utc` or `ITIL_UTC` set to
    /// anything but empty or `0`. Only text output uses it; JSON gives the stored times.
    pub fn time_writer(&self) -> TimeWriter {
        if self.options.utc || self.clock.utc_requested() {
            TimeWriter::utc()
        } else {
            TimeWriter::local(self.clock.local_zone())
        }
    }

    pub fn print(&self, report: &impl Report) -> Result<(), Failure> {
        Ok(self.write_report(report, io::stdout())?)
    }

    pub fn print_failure(&self, failure: &Failure) -> io::Result<()> {
        self.write_report(failure, io::stderr())
    }

    fn write_report(&self, report: &impl Report, mut stream: impl Write) -> io::Result<()> {
        let text = match self.options.format {
            Format::Human => report.human(),
            Format::Json => report.json().to_string(),
        };
        writeln!(stream, "{text}")
    }
}

fn fixed_now(text: &str) -> Result<Timestamp, Failure> {
    text.parse().map_err(|_| {
        let message =
            format!("ITIL_NOW \"{text}\" is not an exact time such as 2026-11-18T09:15:00Z");
        Failure::rejected(message, Vec::new())
    })
}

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

impl ClockSettings {
    fn utc_requested(&self) -> bool {
        self.utc
            .as_deref()
            .is_some_and(|value| !value.is_empty() && value != "0")
    }

    /// A zone that cannot be read is passed over, down to UTC, so no command fails for want of a zone.
    fn local_zone(&self) -> TimeZone {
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
