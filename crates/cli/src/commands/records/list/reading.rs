//! Reads `--where name<op>value` and `--sort [-]name`. A name is a field of the types listed, else a built-in value
//! (`assignee` …), else `created` or `updated`; a name nothing has is passed on as a field, so the kernel refuses it
//! as unknown. A value is read by the field's kind like `--set`, a time of `due`, `created` or `updated` like a
//! datetime field's (`+2h`, `today 18:00`); the kernel checks the rest (kinds, order).

#[cfg(test)]
mod tests;

use kernel::{BuiltinValue, Condition, FieldDefinition, FieldKind, LocalNow, Operand, Sort, Test};
use serde_json::Value;

use super::super::values::read_value;
use crate::failure::Failure;

/// The comparisons a filter can write, longest first so `<=` is not read as `<`.
const OPERATORS: [(&str, Operator); 6] = [
    ("!=", Operator::Ne),
    ("<=", Operator::Le),
    (">=", Operator::Ge),
    ("=", Operator::Eq),
    ("<", Operator::Lt),
    (">", Operator::Gt),
];

#[derive(Debug, Clone, Copy, PartialEq)]
enum Operator {
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
}

/// Every filter, or a refusal listing each one that cannot be read; typed times are read at `local`.
pub(super) fn read_filters(
    raw: &[String],
    fields: &[FieldDefinition],
    local: &LocalNow,
) -> Result<Vec<Condition>, Failure> {
    let read: Vec<Result<Condition, String>> = raw
        .iter()
        .map(|text| read_filter(text, fields, local))
        .collect();
    let unreadable: Vec<String> = read
        .iter()
        .filter_map(|result| result.clone().err())
        .collect();
    if !unreadable.is_empty() {
        return Err(Failure::rejected("the filters cannot be read", unreadable));
    }
    Ok(read.into_iter().filter_map(Result::ok).collect())
}

fn read_filter(
    text: &str,
    fields: &[FieldDefinition],
    local: &LocalNow,
) -> Result<Condition, String> {
    let (name, operator, value) = split_filter(text).ok_or_else(|| {
        format!("\"{text}\" is not a filter such as name=value, name!=value or name<=value")
    })?;
    let on = operand_named(name, fields);
    let kind = value_kind(&on, fields);
    let test = test_of(operator, value, |value| read_value(kind, value, local))
        .map_err(|reason| format!("{name}: {reason}"))?;
    Ok(Condition { on, test })
}

/// The name before the first operator character, the operator, and the value after it.
fn split_filter(text: &str) -> Option<(&str, Operator, &str)> {
    let start = text.find(['=', '!', '<', '>'])?;
    let (name, rest) = text.split_at(start);
    let (symbol, operator) = OPERATORS
        .into_iter()
        .find(|(symbol, _)| rest.starts_with(symbol))?;
    let filled = !name.is_empty();
    filled.then_some((name, operator, &rest[symbol.len()..]))
}

/// An empty value tests for no value (`=`) or any value (`!=`).
fn test_of(
    operator: Operator,
    value: &str,
    read: impl Fn(&str) -> Result<Value, String>,
) -> Result<Test, String> {
    if let Some(test) = presence_test(operator).filter(|_| value.is_empty()) {
        return Ok(test);
    }
    let value = read(value)?;
    Ok(match operator {
        Operator::Eq => Test::Eq(value),
        Operator::Ne => Test::Ne(value),
        Operator::Lt => Test::Lt(value),
        Operator::Le => Test::Le(value),
        Operator::Gt => Test::Gt(value),
        Operator::Ge => Test::Ge(value),
    })
}

fn presence_test(operator: Operator) -> Option<Test> {
    match operator {
        Operator::Eq => Some(Test::Empty),
        Operator::Ne => Some(Test::Present),
        _ => None,
    }
}

/// The kind a value is read by: a list's item kind, since a filter on a list tests one item; text for a name no
/// field has, a datetime for the due, created and updated times.
fn value_kind<'f>(on: &Operand, fields: &'f [FieldDefinition]) -> &'f FieldKind {
    match on {
        Operand::Field(name) => field_kind(name, fields),
        Operand::Builtin(BuiltinValue::Due) | Operand::Created | Operand::Updated => {
            &FieldKind::Datetime
        }
        Operand::Builtin(_) => &FieldKind::Text,
    }
}

fn field_kind<'f>(name: &str, fields: &'f [FieldDefinition]) -> &'f FieldKind {
    match fields.iter().find(|field| field.name == name) {
        Some(field) => match &field.kind {
            FieldKind::List(item) => item,
            kind => kind,
        },
        None => &FieldKind::Text,
    }
}

/// `-name` sorts by the name descending.
pub(super) fn sort_of(key: &str, fields: &[FieldDefinition]) -> Sort {
    let (name, descending) = match key.strip_prefix('-') {
        Some(name) => (name, true),
        None => (key, false),
    };
    let by = operand_named(name, fields);
    Sort { by, descending }
}

fn operand_named(name: &str, fields: &[FieldDefinition]) -> Operand {
    if fields.iter().any(|field| field.name == name) {
        return Operand::field(name);
    }
    if let Some(value) = BuiltinValue::named(name) {
        return Operand::Builtin(value);
    }
    match name {
        "created" | "created_at" => Operand::Created,
        "updated" | "updated_at" => Operand::Updated,
        _ => Operand::field(name),
    }
}
