use std::io;

use kernel::RecordError;
use serde_json::{Value, json};
use storage::{StorageError, ViewsError};

use crate::report::Report;

/// Why a command did not finish; decides what stderr says and the exit code.
#[derive(Debug, thiserror::Error)]
pub enum Failure {
    /// The kernel or storage refused; the owner can fix the input (exit code 1).
    #[error(transparent)]
    Refused(#[from] StorageError),
    /// A command refused the owner's input before it reached storage, for example a bad value or
    /// an unreadable file (exit code 1). Command groups use this instead of adding cases.
    #[error("{message}")]
    Rejected {
        message: String,
        problems: Vec<String>,
    },
    /// Failing to write the output also exits with 1.
    #[error("cannot write the output: {0}")]
    Output(#[from] io::Error),
}

const FAILED: u8 = 1;

/// How to name me, wherever me is needed and nobody is named: `db info`, `record list --view` and `itil status`.
pub const HOW_TO_SET_ME: &str = "set ITIL_USER or run `itil db set me <user>`";

/// A view the kernel refuses is a refusal of the owner's input (exit code 1) like a storage error; every command
/// that adds, reads or runs views reports it so.
impl From<ViewsError> for Failure {
    fn from(error: ViewsError) -> Self {
        match error {
            ViewsError::Refused(refusal) => Failure::rejected(refusal.to_string(), Vec::new()),
            ViewsError::Storage(cause) => Failure::Refused(cause),
        }
    }
}

impl Failure {
    /// A refusal with a message and, when there are several, each problem on its own.
    pub fn rejected(message: impl Into<String>, problems: Vec<String>) -> Self {
        Failure::Rejected {
            message: message.into(),
            problems,
        }
    }

    pub fn exit_code(&self) -> u8 {
        match self {
            Failure::Refused(_) | Failure::Rejected { .. } | Failure::Output(_) => FAILED,
        }
    }

    /// Every problem on its own line; one line when the failure has a single cause.
    pub fn problems(&self) -> Vec<String> {
        match self {
            Failure::Refused(StorageError::Record(RecordError::Invalid { problems })) => {
                problems.iter().map(ToString::to_string).collect()
            }
            Failure::Rejected { problems, .. } if !problems.is_empty() => problems.clone(),
            _ => vec![self.to_string()],
        }
    }

    fn summary(&self) -> String {
        match self {
            Failure::Refused(StorageError::Record(RecordError::Invalid { .. })) => {
                "the record is invalid".to_owned()
            }
            _ => self.to_string(),
        }
    }
}

impl Report for Failure {
    fn human(&self) -> String {
        let lines: Vec<String> = self
            .problems()
            .iter()
            .map(|problem| format!("error: {problem}"))
            .collect();
        lines.join("\n")
    }

    fn json(&self) -> Value {
        json!({ "error": self.summary(), "problems": self.problems() })
    }
}

#[cfg(test)]
mod tests;
