use std::io;

use kernel::RecordError;
use serde_json::{Value, json};
use storage::StorageError;

/// Why a command did not finish; decides what stderr says and the exit code.
#[derive(Debug, thiserror::Error)]
pub enum Failure {
    /// The kernel or storage refused; the owner can fix the input (exit code 1).
    #[error(transparent)]
    Refused(#[from] StorageError),
    #[error("cannot write the output: {0}")]
    Output(#[from] io::Error),
    /// A command group that a later task builds (exit code 2, like a usage error).
    #[error("`itil {group}` is not built yet")]
    NotBuilt { group: &'static str },
}

const REFUSED: u8 = 1;
const USAGE: u8 = 2;

impl Failure {
    pub fn exit_code(&self) -> u8 {
        match self {
            Failure::NotBuilt { .. } => USAGE,
            Failure::Refused(_) | Failure::Output(_) => REFUSED,
        }
    }

    /// Every problem on its own line; one line when the failure has a single cause.
    pub fn problems(&self) -> Vec<String> {
        match self {
            Failure::Refused(StorageError::Record(RecordError::Invalid { problems })) => {
                problems.iter().map(ToString::to_string).collect()
            }
            _ => vec![self.to_string()],
        }
    }

    pub fn human(&self) -> String {
        let lines: Vec<String> = self
            .problems()
            .iter()
            .map(|problem| format!("error: {problem}"))
            .collect();
        lines.join("\n")
    }

    pub fn json(&self) -> Value {
        json!({ "error": self.summary(), "problems": self.problems() })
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

#[cfg(test)]
mod tests;
