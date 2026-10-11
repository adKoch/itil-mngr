//! Checks values against field definitions and reports every problem at once (ADR-006).

mod ordering;
mod value;

#[cfg(test)]
mod tests;

use serde_json::{Map, Value};

use crate::field::FieldDefinition;
use crate::problem::{Problem, Reason};

pub type FieldValues = Map<String, Value>;

/// Returns every problem found; an empty list means the values are valid.
/// Values without a definition are not this function's concern.
pub fn validate(definitions: &[FieldDefinition], values: &FieldValues) -> Vec<Problem> {
    definitions
        .iter()
        .flat_map(|definition| validate_field(definition, values))
        .collect()
}

fn validate_field(definition: &FieldDefinition, values: &FieldValues) -> Vec<Problem> {
    let Some(given) = present_value(values, &definition.name) else {
        return missing_value_problems(definition);
    };
    let mut problems = value::problems(definition, &definition.kind, given);
    if problems.is_empty() {
        problems.extend(ordering::problem(definition, given, values));
    }
    problems
}

/// A JSON null counts as no value.
fn present_value<'a>(values: &'a FieldValues, name: &str) -> Option<&'a Value> {
    values.get(name).filter(|value| !value.is_null())
}

fn missing_value_problems(definition: &FieldDefinition) -> Vec<Problem> {
    if definition.required {
        vec![Problem::new(&definition.name, Reason::Required)]
    } else {
        Vec::new()
    }
}
