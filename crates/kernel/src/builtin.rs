//! The built-in traits (REQ-002 §2.1): scope, assignment and due. Unlike the traits of the library they are not
//! data: their values sit on the base record of every type, and their rules are code (ADR-006). A database turns
//! each one off, on or enforced; all start off, so a 0.1 database behaves as before.

mod modes;
mod old_assignment;
mod rules;
mod values;

#[cfg(test)]
mod tests;

use std::fmt;

use serde::{Deserialize, Serialize};

pub use modes::{BuiltinError, BuiltinModeChanged, BuiltinModes};
pub use old_assignment::{
    AssignmentMoveRefused, OLD_ASSIGNMENT_KEY, RecordRefusal, moving_events_of,
    old_assignment_removal,
};
pub(crate) use rules::problems_of_given;
pub use rules::{BuiltinRules, KnownNames};
pub use values::{BuiltinEdit, BuiltinValue, BuiltinValues};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BuiltinTrait {
    Scope,
    Assignment,
    Due,
}

impl BuiltinTrait {
    pub const ALL: [BuiltinTrait; 3] = [
        BuiltinTrait::Scope,
        BuiltinTrait::Assignment,
        BuiltinTrait::Due,
    ];

    pub fn name(self) -> &'static str {
        match self {
            BuiltinTrait::Scope => "scope",
            BuiltinTrait::Assignment => "assignment",
            BuiltinTrait::Due => "due",
        }
    }

    pub fn named(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|builtin| builtin.name() == name)
    }

    /// Enforcing scope means tokens limited to scopes, which come with the server in 0.3 (REQ-002 §2.1).
    pub fn allows(self, mode: BuiltinMode) -> bool {
        !(self == BuiltinTrait::Scope && mode == BuiltinMode::Enforced)
    }
}

impl fmt::Display for BuiltinTrait {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.name())
    }
}

/// Off: a record may hold no value of the trait. On: it may. Enforced: on, and the values must be known ones
/// (assignment); for due it is the same as on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BuiltinMode {
    #[default]
    Off,
    On,
    Enforced,
}

impl BuiltinMode {
    pub const ALL: [BuiltinMode; 3] = [BuiltinMode::Off, BuiltinMode::On, BuiltinMode::Enforced];

    pub fn name(self) -> &'static str {
        match self {
            BuiltinMode::Off => "off",
            BuiltinMode::On => "on",
            BuiltinMode::Enforced => "enforced",
        }
    }

    pub fn named(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|mode| mode.name() == name)
    }

    pub fn is_off(self) -> bool {
        self == BuiltinMode::Off
    }
}

impl fmt::Display for BuiltinMode {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.name())
    }
}
