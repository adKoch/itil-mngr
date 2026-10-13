//! The value a query compares with, in the form the database compares: datetimes become instants.

use jiff::Timestamp;
use serde_json::Value;

use crate::field::FieldKind;

/// A datetime is an `Integer` of microseconds since the Unix epoch, as `microseconds_since_epoch` gives it.
#[derive(Debug, Clone, PartialEq)]
pub enum Literal {
    Text(String),
    Integer(i64),
    Real(f64),
    Bool(bool),
}

/// The instant of an RFC 3339 time as datetime fields take it; `None` when it is no time. Storage compares
/// stored datetimes through this, so `2026-10-13T10:00:00+02:00` and `2026-10-13T08:00:00Z` are equal.
pub fn microseconds_since_epoch(text: &str) -> Option<i64> {
    let moment: Timestamp = text.parse().ok()?;
    Some(moment.as_microsecond())
}

/// The value as a literal of a scalar kind; `None` when it does not have that kind.
pub(super) fn literal_of(kind: &FieldKind, value: &Value) -> Option<Literal> {
    match kind {
        FieldKind::Number => number_literal(value),
        FieldKind::Bool => value.as_bool().map(Literal::Bool),
        FieldKind::Datetime => microseconds_since_epoch(value.as_str()?).map(Literal::Integer),
        FieldKind::List(_) => None,
        FieldKind::Text
        | FieldKind::Markdown
        | FieldKind::Enum
        | FieldKind::UserReference
        | FieldKind::RecordReference => value.as_str().map(|text| Literal::Text(text.to_owned())),
    }
}

fn number_literal(value: &Value) -> Option<Literal> {
    match value.as_i64() {
        Some(integer) => Some(Literal::Integer(integer)),
        None => value.as_f64().map(Literal::Real),
    }
}
