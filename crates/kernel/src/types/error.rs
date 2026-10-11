//! Why a type is refused.

use std::fmt;

use crate::traits::TraitError;

#[derive(Debug, Clone, PartialEq)]
pub enum TypeError {
    DuplicateKey {
        key: String,
    },
    DuplicatePrefix {
        prefix: String,
    },
    InvalidPrefix {
        prefix: String,
    },
    UnknownTrait {
        key: String,
    },
    TraitRepeated {
        key: String,
    },
    /// An own field that repeats a name or declares an enum without values.
    OwnField(TraitError),
    FieldNameTaken {
        field: String,
        owner: String,
    },
    WorkflowWithoutStates,
    StateRepeated {
        state: String,
    },
    UnknownState {
        state: String,
    },
    UnknownRequiredField {
        state: String,
        field: String,
    },
}

impl fmt::Display for TypeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.message())
    }
}

// The message is spread over two matches so that none passes the function limits.
impl TypeError {
    fn message(&self) -> String {
        match self {
            TypeError::DuplicateKey { key } => format!("type \"{key}\" already exists"),
            TypeError::DuplicatePrefix { prefix } => {
                format!("prefix \"{prefix}\" belongs to another type")
            }
            TypeError::InvalidPrefix { prefix } => {
                format!("prefix \"{prefix}\" must be capital letters A-Z")
            }
            TypeError::UnknownTrait { key } => format!("no trait \"{key}\" in the library"),
            TypeError::TraitRepeated { key } => format!("trait \"{key}\" is used twice"),
            _ => self.content_message(),
        }
    }

    fn content_message(&self) -> String {
        match self {
            TypeError::OwnField(cause) => format!("own field: {cause}"),
            TypeError::FieldNameTaken { field, owner } => {
                format!("field \"{field}\" already exists in {owner}")
            }
            TypeError::WorkflowWithoutStates => "the workflow has no states".to_owned(),
            TypeError::StateRepeated { state } => format!("state \"{state}\" is declared twice"),
            TypeError::UnknownState { state } => format!("no state \"{state}\" in the workflow"),
            TypeError::UnknownRequiredField { state, field } => {
                format!("required on \"{state}\": the type has no field \"{field}\"")
            }
            _ => unreachable!("message handles the other variants"),
        }
    }
}

impl std::error::Error for TypeError {}
