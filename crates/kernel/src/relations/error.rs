//! Why a link change is refused.

use std::fmt;

use super::RelationKind;

#[derive(Debug, Clone, PartialEq)]
pub enum RelationError {
    UnknownKind(String),
    LinkToSelf,
    AlreadyLinked,
    NotLinked,
}

impl fmt::Display for RelationError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RelationError::UnknownKind(given) => {
                let known: Vec<&str> = RelationKind::ALL.iter().map(|kind| kind.name()).collect();
                write!(
                    formatter,
                    "unknown relation kind \"{given}\"; the known kinds are {}",
                    known.join(", ")
                )
            }
            RelationError::LinkToSelf => write!(formatter, "a record cannot be linked to itself"),
            RelationError::AlreadyLinked => {
                write!(formatter, "the records are already linked that way")
            }
            RelationError::NotLinked => write!(formatter, "the records are not linked that way"),
        }
    }
}

impl std::error::Error for RelationError {}
