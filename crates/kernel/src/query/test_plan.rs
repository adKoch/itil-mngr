//! Checks a condition's test against the kind of the value it tests.

use serde_json::Value;

use crate::field::FieldKind;

use super::literal::literal_of;
use super::plan::{Comparison, PlannedTest};
use super::{Operand, QueryError, Test};

pub(super) fn planned_test(
    operand: &Operand,
    kind: &FieldKind,
    test: &Test,
) -> Result<PlannedTest, QueryError> {
    match comparison_of(test) {
        Some((comparison, value)) => compared(operand, kind, comparison, value),
        None if *test == Test::Empty => Ok(PlannedTest::Empty),
        None => Ok(PlannedTest::Present),
    }
}

/// The kind a compared value has: a list's item kind, or the kind itself.
pub(super) fn value_kind(kind: &FieldKind) -> &FieldKind {
    match kind {
        FieldKind::List(item) => item,
        scalar => scalar,
    }
}

fn comparison_of(test: &Test) -> Option<(Comparison, &Value)> {
    match test {
        Test::Eq(value) => Some((Comparison::Eq, value)),
        Test::Ne(value) => Some((Comparison::Ne, value)),
        Test::Lt(value) => Some((Comparison::Lt, value)),
        Test::Le(value) => Some((Comparison::Le, value)),
        Test::Gt(value) => Some((Comparison::Gt, value)),
        Test::Ge(value) => Some((Comparison::Ge, value)),
        Test::Empty | Test::Present => None,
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
