//! What validation reports: the field and the declared check it failed.

use std::fmt;

use crate::builtin::BuiltinTrait;
use crate::field::FieldKind;

#[derive(Debug, Clone, PartialEq)]
pub struct Problem {
    pub field: String,
    pub reason: Reason,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Reason {
    Required,
    WrongKind {
        expected: FieldKind,
    },
    NotAllowed {
        allowed: Vec<String>,
    },
    BelowMin {
        min: f64,
    },
    AboveMax {
        max: f64,
    },
    NotAfter {
        other_field: String,
    },
    /// No trait of the record's type, and no own field of it, has this field.
    UnknownField,
    /// The type's `required_on` rule for the record's state asks for this field.
    RequiredOnState {
        state: String,
    },
    /// A value of a built-in trait the database has turned off.
    BuiltinOff {
        builtin: BuiltinTrait,
    },
    /// Not one of the known scopes, users or groups; `known_as` says which.
    NotKnown {
        value: String,
        known_as: String,
    },
}

impl Problem {
    pub fn new(field: &str, reason: Reason) -> Self {
        Problem {
            field: field.to_owned(),
            reason,
        }
    }
}

impl fmt::Display for Problem {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}: {}", self.field, self.reason)
    }
}

impl fmt::Display for Reason {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Reason::Required => formatter.write_str("is required"),
            Reason::WrongKind { expected } => write!(formatter, "expected kind {expected}"),
            Reason::NotAllowed { allowed } => {
                write!(formatter, "must be one of {}", allowed.join(", "))
            }
            Reason::BelowMin { min } => write!(formatter, "must be at least {min}"),
            Reason::AboveMax { max } => write!(formatter, "must be at most {max}"),
            Reason::NotAfter { other_field } => write!(formatter, "must be after {other_field}"),
            Reason::UnknownField => formatter.write_str("is not a field of the record's type"),
            Reason::RequiredOnState { state } => {
                write!(formatter, "is required in state \"{state}\"")
            }
            Reason::BuiltinOff { builtin } => {
                write!(
                    formatter,
                    "cannot be set while the built-in trait {builtin} is off"
                )
            }
            Reason::NotKnown { value, known_as } => {
                write!(formatter, "\"{value}\" is not a known {known_as}")
            }
        }
    }
}
