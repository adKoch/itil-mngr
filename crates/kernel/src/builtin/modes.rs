//! The mode a database gives each built-in trait, and the event that changes one.

use std::fmt;

use serde::{Deserialize, Serialize};

use super::{BuiltinMode, BuiltinTrait};

/// The default is every built-in off: a 0.1 database.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BuiltinModes {
    pub scope: BuiltinMode,
    pub assignment: BuiltinMode,
    pub due: BuiltinMode,
}

impl BuiltinModes {
    pub fn mode_of(&self, builtin: BuiltinTrait) -> BuiltinMode {
        match builtin {
            BuiltinTrait::Scope => self.scope,
            BuiltinTrait::Assignment => self.assignment,
            BuiltinTrait::Due => self.due,
        }
    }

    /// The event that gives the built-in the mode; `None` when it has that mode already.
    pub fn change_of(
        &self,
        builtin: BuiltinTrait,
        mode: BuiltinMode,
        at: &str,
    ) -> Result<Option<BuiltinModeChanged>, BuiltinError> {
        if !builtin.allows(mode) {
            return Err(BuiltinError::ModeNotAvailable { builtin, mode });
        }
        let from = self.mode_of(builtin);
        Ok((from != mode).then(|| BuiltinModeChanged {
            builtin,
            from,
            to: mode,
            at: at.to_owned(),
        }))
    }

    /// Replays a mode change, so storage can log changes and rebuild the modes.
    pub fn apply(&mut self, change: &BuiltinModeChanged) {
        *self.mode_slot(change.builtin) = change.to;
    }

    fn mode_slot(&mut self, builtin: BuiltinTrait) -> &mut BuiltinMode {
        match builtin {
            BuiltinTrait::Scope => &mut self.scope,
            BuiltinTrait::Assignment => &mut self.assignment,
            BuiltinTrait::Due => &mut self.due,
        }
    }
}

/// A schema event: a database turned a built-in trait off, on or enforced.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BuiltinModeChanged {
    pub builtin: BuiltinTrait,
    pub from: BuiltinMode,
    pub to: BuiltinMode,
    pub at: String,
}

impl BuiltinModeChanged {
    /// The name of the event's kind in the event log.
    pub fn kind(&self) -> &'static str {
        "builtin_mode_changed"
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BuiltinError {
    ModeNotAvailable {
        builtin: BuiltinTrait,
        mode: BuiltinMode,
    },
}

impl fmt::Display for BuiltinError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BuiltinError::ModeNotAvailable { builtin, mode } => {
                write!(
                    formatter,
                    "the built-in trait {builtin} cannot be {mode} yet"
                )
            }
        }
    }
}

impl std::error::Error for BuiltinError {}
