//! What a built-in value given to a record must meet: its trait is not off, the text is not blank, a due is a time,
//! a scope is a known one, and with assignment enforced the assignee and group are known ones.

use jiff::Timestamp;

use super::{BuiltinMode, BuiltinModes, BuiltinValue};
use crate::field::FieldKind;
use crate::problem::{Problem, Reason};

/// The names a value may take; storage reads them from the database (the kernel has no IO).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct KnownNames {
    pub scopes: Vec<String>,
    pub users: Vec<String>,
    pub groups: Vec<String>,
}

/// The modes and the known names a record change is checked against; the default is every built-in off.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct BuiltinRules {
    pub modes: BuiltinModes,
    pub known: KnownNames,
}

/// Only values given are checked, never the ones a record holds: a record that got a value while its trait was on
/// can still be changed after the trait is turned off, and clearing a value is always allowed.
pub(crate) fn problems_of_given<'a>(
    rules: &BuiltinRules,
    given: impl Iterator<Item = (BuiltinValue, &'a str)>,
) -> Vec<Problem> {
    given
        .filter_map(|(value, text)| problem_of(rules, value, text))
        .collect()
}

fn problem_of(rules: &BuiltinRules, value: BuiltinValue, text: &str) -> Option<Problem> {
    let reason = reason_of(rules, value, text)?;
    Some(Problem::new(value.name(), reason))
}

fn reason_of(rules: &BuiltinRules, value: BuiltinValue, text: &str) -> Option<Reason> {
    let builtin = value.builtin_trait();
    let mode = rules.modes.mode_of(builtin);
    if mode.is_off() {
        return Some(Reason::BuiltinOff { builtin });
    }
    if text.trim().is_empty() {
        return Some(Reason::Required);
    }
    match value {
        BuiltinValue::Due => due_reason(text),
        BuiltinValue::Scope => unknown_reason(&rules.known.scopes, text, "scope"),
        BuiltinValue::Assignee if mode == BuiltinMode::Enforced => {
            unknown_reason(&rules.known.users, text, "user")
        }
        BuiltinValue::Group if mode == BuiltinMode::Enforced => {
            unknown_reason(&rules.known.groups, text, "group")
        }
        BuiltinValue::Assignee | BuiltinValue::Group => None,
    }
}

fn due_reason(text: &str) -> Option<Reason> {
    text.parse::<Timestamp>()
        .is_err()
        .then_some(Reason::WrongKind {
            expected: FieldKind::Datetime,
        })
}

fn unknown_reason(known: &[String], text: &str, known_as: &str) -> Option<Reason> {
    (!known.iter().any(|name| name == text)).then(|| Reason::NotKnown {
        value: text.to_owned(),
        known_as: known_as.to_owned(),
    })
}
