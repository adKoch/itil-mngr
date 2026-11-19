use std::io;

use kernel::RecordError;
use serde_json::{Value, json};
use storage::{StorageError, ViewsError};

use crate::context::TimeWriter;
use crate::report::Report;

mod conflict;

/// Why a command did not finish; decides what stderr says and the exit code.
#[derive(Debug, thiserror::Error)]
pub enum Failure {
    /// The kernel or storage refused; the owner can fix the input (exit code 1). An exclusive-window conflict
    /// (`StorageError::WindowConflict`) is the one refusal with its own exit code, 3: the input is right, the
    /// window is taken.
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
const TAKEN: u8 = 3;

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
            Failure::Refused(StorageError::WindowConflict { .. }) => TAKEN,
            Failure::Refused(_) | Failure::Rejected { .. } | Failure::Output(_) => FAILED,
        }
    }

    /// The failure as stderr shows it: the text writes a conflict's times with `times`, the JSON keeps them as
    /// stored (REQ-003 §6).
    pub fn for_people<'a>(&'a self, times: &'a TimeWriter) -> FailureForPeople<'a> {
        FailureForPeople {
            failure: self,
            times,
        }
    }

    /// Every problem on its own line, times as stored; one line when the failure has a single cause.
    pub fn problems(&self) -> Vec<String> {
        match self {
            Failure::Refused(StorageError::Record(RecordError::Invalid { problems })) => {
                problems.iter().map(ToString::to_string).collect()
            }
            Failure::Refused(StorageError::WindowConflict { held }) => conflict::stored_lines(held),
            Failure::Rejected { problems, .. } if !problems.is_empty() => problems.clone(),
            _ => vec![self.to_string()],
        }
    }

    /// The problems with a conflict's times written by `times`.
    fn problems_for_people(&self, times: &TimeWriter) -> Vec<String> {
        match self {
            Failure::Refused(StorageError::WindowConflict { held }) => conflict::lines(held, times),
            _ => self.problems(),
        }
    }

    /// `{"error", "problems"}` and, for a conflict, the records in the way; times as stored.
    pub fn json(&self) -> Value {
        let mut value = json!({ "error": self.summary(), "problems": self.problems() });
        if let Failure::Refused(StorageError::WindowConflict { held }) = self {
            value["conflicts"] = conflict::listed(held);
        }
        value
    }

    fn summary(&self) -> String {
        match self {
            Failure::Refused(StorageError::Record(RecordError::Invalid { .. })) => {
                "the record is invalid".to_owned()
            }
            Failure::Refused(StorageError::WindowConflict { .. }) => conflict::SUMMARY.to_owned(),
            _ => self.to_string(),
        }
    }
}

/// A failure with the writer of its times, as `Context::print_failure` prints it.
pub struct FailureForPeople<'a> {
    failure: &'a Failure,
    times: &'a TimeWriter,
}

impl Report for FailureForPeople<'_> {
    fn human(&self) -> String {
        let problems = self.failure.problems_for_people(self.times);
        let lines: Vec<String> = problems
            .iter()
            .map(|problem| format!("error: {problem}"))
            .collect();
        lines.join("\n")
    }

    fn json(&self) -> Value {
        self.failure.json()
    }
}

#[cfg(test)]
mod tests;
