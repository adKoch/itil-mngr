//! Why a query is refused; each refusal names the part of the query.

use std::fmt;

use crate::field::FieldKind;
use crate::types::TypeError;

#[derive(Debug, Clone, PartialEq)]
pub enum QueryError {
    UnknownType(String),
    /// No type the query reaches has the state.
    UnknownState(String),
    /// No type the query reaches has the field.
    UnknownField(String),
    /// The value does not have the operand's kind.
    WrongKind {
        operand: String,
        expected: FieldKind,
    },
    /// `lt`, `le`, `gt` or `ge` on an operand that is neither a number nor a datetime.
    NotOrdered {
        operand: String,
        kind: FieldKind,
    },
    /// Sorting by a list.
    NotSortable {
        operand: String,
        kind: FieldKind,
    },
    /// A part holds more than its bound (`bounds.rs`); conditions count each `any_of` alternative.
    TooLarge {
        part: &'static str,
        most: usize,
    },
    /// An `any_of` group without conditions, which no record could match.
    EmptyAnyOf,
    /// The query tests `me` and nobody is named.
    MeNotSet,
    /// The stored types do not load; storage keeps them loadable, so this means a damaged database.
    Type(TypeError),
}

impl fmt::Display for QueryError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            QueryError::UnknownType(name) => write!(formatter, "there is no type \"{name}\""),
            QueryError::UnknownState(name) => {
                write!(formatter, "no type queried has a state \"{name}\"")
            }
            QueryError::UnknownField(name) => {
                write!(formatter, "no type queried has a field \"{name}\"")
            }
            QueryError::WrongKind { operand, expected } => {
                write!(formatter, "{operand}: expected a value of kind {expected}")
            }
            QueryError::NotOrdered { operand, kind } => write!(
                formatter,
                "{operand}: a {kind} has no order; only numbers and datetimes compare"
            ),
            QueryError::NotSortable { operand, kind } => {
                write!(formatter, "{operand}: a {kind} cannot be sorted by")
            }
            QueryError::TooLarge { part, most } => {
                write!(formatter, "a query holds at most {most} {part}")
            }
            QueryError::EmptyAnyOf => {
                write!(formatter, "an any_of group needs at least one condition")
            }
            QueryError::MeNotSet => write!(formatter, "the query compares with me, who is not set"),
            QueryError::Type(error) => write!(formatter, "the stored types do not load: {error}"),
        }
    }
}

impl std::error::Error for QueryError {}

impl From<TypeError> for QueryError {
    fn from(error: TypeError) -> Self {
        QueryError::Type(error)
    }
}
