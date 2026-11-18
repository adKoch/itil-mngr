//! The times the reserve commands take: `--from`, and an end given as a length (`--for 2h`) or a time
//! (`--until 14:30`); exactly one of the two, else a usage error (exit code 2).

use clap::Args as ClapArgs;
use jiff::{SignedDuration, Timestamp};
use kernel::{LocalNow, TimeInputError, read_duration, read_time};

use crate::failure::Failure;

/// The heading of a time or length that cannot be read.
const UNREADABLE: &str = "the time cannot be read";

#[derive(ClapArgs)]
#[group(required = true, multiple = false)]
pub struct EndOptions {
    /// How long: 2h, 90m, 1d
    #[arg(long = "for", value_name = "DURATION")]
    length: Option<String>,
    /// Until when: +2h, today 14:30, tomorrow, ISO 8601
    #[arg(long, value_name = "TIME", allow_hyphen_values = true)]
    until: Option<String>,
}

/// Where a window ends: a length after a time, or a time of its own.
pub enum End {
    Lasting(SignedDuration),
    At(Timestamp),
}

impl EndOptions {
    /// The end the options give; clap lets exactly one of them through.
    pub fn read(&self, local: &LocalNow) -> Result<End, Failure> {
        match &self.until {
            Some(until) => read_option_time("--until", until, local).map(End::At),
            None => read_length(self.length.as_deref().unwrap_or_default()),
        }
    }
}

fn read_length(text: &str) -> Result<End, Failure> {
    read_duration(text)
        .map(End::Lasting)
        .map_err(|error| unreadable("--for", &error))
}

impl End {
    /// The end of a window measured from `from`; a length past the last time jiff knows is refused.
    pub fn after(&self, from: Timestamp) -> Result<Timestamp, Failure> {
        match self {
            End::At(end) => Ok(*end),
            End::Lasting(length) => from.checked_add(*length).map_err(|_| too_late()),
        }
    }
}

fn too_late() -> Failure {
    let problem = "--for: the end would be past the year 9999".to_owned();
    Failure::rejected(UNREADABLE, vec![problem])
}

/// A time an option gives, read at `local`.
pub fn read_option_time(option: &str, text: &str, local: &LocalNow) -> Result<Timestamp, Failure> {
    read_time(text, local).map_err(|error| unreadable(option, &error))
}

fn unreadable(option: &str, error: &TimeInputError) -> Failure {
    Failure::rejected(UNREADABLE, vec![format!("{option}: {error}")])
}
