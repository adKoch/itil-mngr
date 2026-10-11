//! The `after` check: one datetime field must come strictly after another.

use jiff::Timestamp;
use serde_json::Value;

use super::{FieldValues, present_value};
use crate::field::FieldDefinition;
use crate::problem::{Problem, Reason};

pub(super) fn problem(
    definition: &FieldDefinition,
    given: &Value,
    values: &FieldValues,
) -> Option<Problem> {
    let other_field = definition.after.as_deref()?;
    let this_moment = parse_moment(given)?;
    let other_moment = parse_moment(present_value(values, other_field)?)?;
    (this_moment <= other_moment).then(|| {
        let reason = Reason::NotAfter {
            other_field: other_field.to_owned(),
        };
        Problem::new(&definition.name, reason)
    })
}

/// An unparsable other value is that field's own problem, so it is not reported again here.
fn parse_moment(value: &Value) -> Option<Timestamp> {
    value.as_str()?.parse().ok()
}

pub(super) fn is_datetime(value: &Value) -> bool {
    parse_moment(value).is_some()
}
