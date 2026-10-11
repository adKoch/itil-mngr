//! Checks one value against its field kind and the checks declared for the kind.

use serde_json::Value;

use super::ordering::is_datetime;
use crate::field::{FieldDefinition, FieldKind};
use crate::problem::{Problem, Reason};

pub(super) fn problems(
    definition: &FieldDefinition,
    kind: &FieldKind,
    value: &Value,
) -> Vec<Problem> {
    if let FieldKind::List(item_kind) = kind {
        return list_problems(definition, item_kind, value);
    }
    if !has_kind(kind, value) {
        return vec![wrong_kind(definition, kind)];
    }
    declared_check_problem(definition, kind, value)
        .into_iter()
        .collect()
}

fn list_problems(
    definition: &FieldDefinition,
    item_kind: &FieldKind,
    value: &Value,
) -> Vec<Problem> {
    let Some(items) = value.as_array() else {
        let list_kind = FieldKind::List(Box::new(item_kind.clone()));
        return vec![wrong_kind(definition, &list_kind)];
    };
    items
        .iter()
        .flat_map(|item| problems(definition, item_kind, item))
        .collect()
}

fn has_kind(kind: &FieldKind, value: &Value) -> bool {
    match kind {
        FieldKind::Number => value.is_number(),
        FieldKind::Bool => value.is_boolean(),
        FieldKind::Datetime => is_datetime(value),
        FieldKind::List(_) => value.is_array(),
        FieldKind::Text
        | FieldKind::Markdown
        | FieldKind::Enum
        | FieldKind::UserReference
        | FieldKind::RecordReference => value.is_string(),
    }
}

fn wrong_kind(definition: &FieldDefinition, expected: &FieldKind) -> Problem {
    let reason = Reason::WrongKind {
        expected: expected.clone(),
    };
    Problem::new(&definition.name, reason)
}

fn declared_check_problem(
    definition: &FieldDefinition,
    kind: &FieldKind,
    value: &Value,
) -> Option<Problem> {
    let reason = match kind {
        FieldKind::Enum => enum_reason(definition, value)?,
        FieldKind::Number => range_reason(definition, value.as_f64()?)?,
        _ => return None,
    };
    Some(Problem::new(&definition.name, reason))
}

fn enum_reason(definition: &FieldDefinition, value: &Value) -> Option<Reason> {
    let chosen = value.as_str()?;
    let is_allowed = definition.values.iter().any(|allowed| allowed == chosen);
    (!is_allowed).then(|| Reason::NotAllowed {
        allowed: definition.values.clone(),
    })
}

fn range_reason(definition: &FieldDefinition, number: f64) -> Option<Reason> {
    match (definition.min, definition.max) {
        (Some(min), _) if number < min => Some(Reason::BelowMin { min }),
        (_, Some(max)) if number > max => Some(Reason::AboveMax { max }),
        _ => None,
    }
}
