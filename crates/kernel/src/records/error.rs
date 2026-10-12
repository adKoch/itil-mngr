//! Why a record change is refused.

use std::fmt;

use crate::problem::Problem;

#[derive(Debug, Clone, PartialEq)]
pub enum RecordError {
    /// The change would leave the record with these problems.
    Invalid {
        problems: Vec<Problem>,
    },
    TransitionNotAllowed {
        from: String,
        to: String,
    },
}

impl fmt::Display for RecordError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RecordError::Invalid { problems } => {
                let described: Vec<String> = problems.iter().map(Problem::to_string).collect();
                write!(formatter, "invalid record: {}", described.join("; "))
            }
            RecordError::TransitionNotAllowed { from, to } => write!(
                formatter,
                "the workflow does not allow moving from \"{from}\" to \"{to}\""
            ),
        }
    }
}

impl std::error::Error for RecordError {}
