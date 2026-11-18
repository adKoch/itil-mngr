//! Why a view is refused; each refusal names the view.

use std::fmt;

use crate::query::QueryError;

#[derive(Debug, Clone, PartialEq)]
pub enum ViewError {
    KeyInUse {
        key: String,
    },
    BlankKey,
    /// `record list --view` names the view in one word.
    KeyWithSpace {
        key: String,
    },
    BlankName {
        key: String,
    },
    Unknown {
        key: String,
    },
    /// The types refuse the view's query.
    Query {
        key: String,
        error: QueryError,
    },
    /// A column names a value the queried types do not have.
    Column {
        key: String,
        error: QueryError,
    },
    /// More columns than a view may show (`MOST_COLUMNS`).
    TooManyColumns {
        key: String,
        most: usize,
    },
}

impl fmt::Display for ViewError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ViewError::KeyInUse { key } => write!(formatter, "view \"{key}\" already exists"),
            ViewError::BlankKey => write!(formatter, "a view key cannot be blank"),
            ViewError::KeyWithSpace { key } => {
                write!(formatter, "view key \"{key}\" cannot hold spaces")
            }
            ViewError::BlankName { key } => write!(formatter, "view \"{key}\" needs a name"),
            ViewError::Unknown { key } => write!(formatter, "there is no view \"{key}\""),
            ViewError::Query { key, error } => write!(formatter, "view \"{key}\": {error}"),
            ViewError::Column { key, error } => {
                write!(formatter, "view \"{key}\", column: {error}")
            }
            ViewError::TooManyColumns { key, most } => {
                write!(formatter, "view \"{key}\" shows at most {most} columns")
            }
        }
    }
}

impl std::error::Error for ViewError {}
