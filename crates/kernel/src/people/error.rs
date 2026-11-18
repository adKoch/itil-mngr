//! Why a user or group change is refused.

use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PeopleError {
    /// `kind` is "user" or "group".
    BlankKey {
        kind: &'static str,
    },
    UserExists {
        key: String,
    },
    GroupExists {
        key: String,
    },
    UnknownUser {
        key: String,
    },
    UnknownGroup {
        key: String,
    },
    AlreadyMember {
        group: String,
        user: String,
    },
}

impl fmt::Display for PeopleError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PeopleError::BlankKey { kind } => {
                write!(formatter, "a {kind} needs a key that is not blank")
            }
            PeopleError::UserExists { key } => write!(formatter, "user \"{key}\" already exists"),
            PeopleError::GroupExists { key } => write!(formatter, "group \"{key}\" already exists"),
            PeopleError::UnknownUser { key } => write!(formatter, "there is no user \"{key}\""),
            PeopleError::UnknownGroup { key } => write!(formatter, "there is no group \"{key}\""),
            PeopleError::AlreadyMember { group, user } => write!(
                formatter,
                "user \"{user}\" is already a member of group \"{group}\""
            ),
        }
    }
}

impl std::error::Error for PeopleError {}
