//! The `assignment` trait that 0.1's pack gave every type (`assignee`, `assignment_group`): turning the built-in
//! assignment on moves its values to the built-in values and removes the trait, so no value is lost (REQ-002 §2.1).

use std::fmt;

use super::rules::problems_of_given;
use super::{BuiltinRules, BuiltinTrait, BuiltinValue};
use crate::problem::Problem;
use crate::records::{Record, RecordEvent};
use crate::traits::{Trait, TraitLibrary, TraitRemoval};
use crate::types::TypeCatalog;

/// The key of the old trait in a database made by 0.1.
const OLD_ASSIGNMENT_KEY: &str = "assignment";

/// The removal that takes the old trait off its types, or `None` when the library has no such trait: a trait
/// keyed `assignment`, base as 0.1 loaded it, whose fields are all names of the built-in assignment's values.
pub fn old_assignment_removal(
    library: &TraitLibrary,
    catalog: &TypeCatalog,
) -> Option<TraitRemoval> {
    let old = library
        .get(OLD_ASSIGNMENT_KEY)
        .filter(|found| is_old_assignment(found))?;
    // 0.1 loaded it as a base trait, which the library will not plan to remove; a custom copy plans the same.
    let mut trial = TraitLibrary::new();
    trial.add_custom(old.clone()).ok()?;
    let plan = catalog.plan_removal(OLD_ASSIGNMENT_KEY, &trial).ok()?;
    Some(TraitRemoval {
        removed: old.clone(),
        plan,
    })
}

/// 0.1's pack loaded it as a base trait; a custom one, added by a user or brought back by a restore, is left alone.
fn is_old_assignment(candidate: &Trait) -> bool {
    let assignment_value = |name: &str| {
        BuiltinValue::named(name)
            .is_some_and(|value| value.builtin_trait() == BuiltinTrait::Assignment)
    };
    candidate.is_base()
        && !candidate.fields.is_empty()
        && candidate
            .fields
            .iter()
            .all(|field| assignment_value(&field.name))
}

/// Every record's moving events, in order; or, when any is refused, every refused record at once.
pub fn moving_events_of(
    records: &[Record],
    rules: &BuiltinRules,
    at: &str,
) -> Result<Vec<Vec<RecordEvent>>, AssignmentMoveRefused> {
    let (moves, refused): (Vec<_>, Vec<_>) = records
        .iter()
        .map(|record| moving_events(record, rules, at))
        .partition(Result::is_ok);
    if refused.is_empty() {
        return Ok(moves.into_iter().filter_map(Result::ok).collect());
    }
    let records = refused.into_iter().filter_map(Result::err).collect();
    Err(AssignmentMoveRefused { records })
}

/// The `builtin_changed` events that give the record, as built-in values, what it holds in the old trait's fields;
/// checked like values given to the record. A blank value is no value and does not move.
fn moving_events(
    record: &Record,
    rules: &BuiltinRules,
    at: &str,
) -> Result<Vec<RecordEvent>, RecordRefusal> {
    let moving: Vec<(BuiltinValue, String)> = [BuiltinValue::Assignee, BuiltinValue::Group]
        .into_iter()
        .filter_map(|value| Some((value, old_text(record, value)?)))
        .collect();
    check_moving(record, &moving, rules)?;
    Ok(moving
        .into_iter()
        .filter_map(|(value, text)| builtin_changed(record, value, text, at))
        .collect())
}

fn check_moving(
    record: &Record,
    moving: &[(BuiltinValue, String)],
    rules: &BuiltinRules,
) -> Result<(), RecordRefusal> {
    let given = moving.iter().map(|(value, text)| (*value, text.as_str()));
    let problems = problems_of_given(rules, given);
    if problems.is_empty() {
        return Ok(());
    }
    Err(RecordRefusal {
        record: record.key.clone(),
        problems,
    })
}

/// The text the record holds in the old field of that name; a value that is not text moves as its JSON.
fn old_text(record: &Record, value: BuiltinValue) -> Option<String> {
    let held = record
        .fields
        .get(value.name())
        .filter(|held| !held.is_null())?;
    let text = held
        .as_str()
        .map_or_else(|| held.to_string(), str::to_owned);
    (!text.trim().is_empty()).then_some(text)
}

fn builtin_changed(
    record: &Record,
    value: BuiltinValue,
    text: String,
    at: &str,
) -> Option<RecordEvent> {
    let from = record.builtin.get(value).map(str::to_owned);
    (from.as_deref() != Some(text.as_str())).then(|| RecordEvent::BuiltinChanged {
        id: record.id.clone(),
        value,
        from,
        to: Some(text),
        at: at.to_owned(),
    })
}

/// A record whose old values the built-in assignment refuses, with what is wrong with each.
#[derive(Debug, Clone, PartialEq)]
pub struct RecordRefusal {
    pub record: String,
    pub problems: Vec<Problem>,
}

/// Why the values of the old trait cannot move: every refused record, so the whole move is refused at once.
#[derive(Debug, Clone, PartialEq)]
pub struct AssignmentMoveRefused {
    pub records: Vec<RecordRefusal>,
}

impl fmt::Display for AssignmentMoveRefused {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let named: Vec<String> = self
            .records
            .iter()
            .flat_map(|refused| {
                refused
                    .problems
                    .iter()
                    .map(|problem| format!("{} {problem}", refused.record))
            })
            .collect();
        write!(
            formatter,
            "the values of the old {OLD_ASSIGNMENT_KEY} trait cannot move to the built-in values: {}",
            named.join("; ")
        )
    }
}

impl std::error::Error for AssignmentMoveRefused {}

#[cfg(test)]
mod tests;
