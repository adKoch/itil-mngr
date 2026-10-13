//! Checks a condition's test against the kind of the value it tests.

use serde_json::Value;

use crate::field::FieldKind;

use super::literal::literal_of;
use super::plan::{Comparison, PlannedTest};
use super::relative::is_relative;
use super::{Operand, QueryError, Test};

pub(super) fn planned_test(
    operand: &Operand,
    kind: &FieldKind,
    test: &Test,
) -> Result<PlannedTest, QueryError> {
    let compare = |comparison, value| compared(operand, kind, comparison, value);
    match test {
        Test::Eq(value) => compare(Comparison::Eq, value),
        Test::Ne(value) => compare(Comparison::Ne, value),
        Test::Lt(value) => compare(Comparison::Lt, value),
        Test::Le(value) => compare(Comparison::Le, value),
        Test::Gt(value) => compare(Comparison::Gt, value),
        Test::Ge(value) => compare(Comparison::Ge, value),
        Test::Empty => Ok(PlannedTest::Empty),
        Test::Present => Ok(PlannedTest::Present),
        Test::Me | Test::MyGroups => Err(QueryError::MeNotSet),
    }
}

/// The kind a compared value has: a list's item kind, or the kind itself.
pub(super) fn value_kind(kind: &FieldKind) -> &FieldKind {
    match kind {
        FieldKind::List(item) => item,
        scalar => scalar,
    }
}

/// Only numbers and datetimes compare by order, and a list never does; the value must have the operand's kind
/// (the item kind of a list).
fn compared(
    operand: &Operand,
    kind: &FieldKind,
    comparison: Comparison,
    value: &Value,
) -> Result<PlannedTest, QueryError> {
    let ordered = matches!(kind, FieldKind::Number | FieldKind::Datetime);
    if comparison.is_ordering() && !ordered {
        let operand = operand.name().to_owned();
        return Err(QueryError::NotOrdered {
            operand,
            kind: kind.clone(),
        });
    }
    if is_relative(value) {
        let operand = operand.name().to_owned();
        return Err(QueryError::NowNotGiven { operand });
    }
    let expected = value_kind(kind);
    let literal = literal_of(expected, value).ok_or_else(|| QueryError::WrongKind {
        operand: operand.name().to_owned(),
        expected: expected.clone(),
    })?;
    Ok(PlannedTest::Compare {
        comparison,
        literal,
    })
}
