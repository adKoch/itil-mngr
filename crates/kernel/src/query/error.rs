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
    /// The query tests `me` or `my_groups` and nobody is named.
    MeNotSet,
    /// A time relative to now that is no `{"now": "<offset>"}` with an offset such as `-24h` or `7d`.
    UnreadableRelativeTime {
        operand: String,
        given: String,
    },
    /// A time relative to now tested with `eq` or `ne`, which no record would meet to the microsecond.
    RelativeEquality {
        operand: String,
    },
    /// A time relative to now left in a query planned without the time it runs (`Query::resolve`).
    NowNotGiven {
        operand: String,
    },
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
            QueryError::UnreadableRelativeTime { operand, given } => write!(
                formatter,
                "{operand}: {given} is no time relative to now; write one like {{\"now\": \"-24h\"}} or {{\"now\": \"7d\"}}"
            ),
            QueryError::RelativeEquality { operand } => write!(
                formatter,
                "{operand}: a time relative to now compares only with lt, le, gt or ge"
            ),
            QueryError::NowNotGiven { operand } => write!(
                formatter,
                "{operand}: compares with a time relative to now, but the time the query runs is not given"
            ),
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
