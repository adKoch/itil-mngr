//! Why typed input is not read as a time or a length; each refusal names the input and the forms that are read.

use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub enum TimeInputError {
    UnreadableTime { input: String },
    UnreadableDuration { input: String },
}

/// The forms `read_time` reads, for the person who typed something else.
const TIME_FORMS: &str = "now, +2h, -30m, +1d (s, m, h, d, w), today or tomorrow with an optional HH:MM, \
    DD.MM.YYYY with an optional HH:MM or HH:MM:SS and an optional UTC or +HH:MM (18.11.2026 14:30, 18.11.2026 14:30:15, \
    18.11.2026), or ISO 8601 (2026-11-20T08:00Z, 2026-11-20T09:00+01:00, 2026-11-20)";

/// The forms `read_duration` reads.
const DURATION_FORMS: &str = "2h, 90m, 1d (s, m, h, d, w) or ISO 8601 (PT2H), not negative";

impl fmt::Display for TimeInputError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TimeInputError::UnreadableTime { input } => {
                write!(formatter, "cannot read time \"{input}\": give {TIME_FORMS}")
            }
            TimeInputError::UnreadableDuration { input } => {
                write!(
                    formatter,
                    "cannot read duration \"{input}\": give {DURATION_FORMS}"
                )
            }
        }
    }
}

impl std::error::Error for TimeInputError {}
