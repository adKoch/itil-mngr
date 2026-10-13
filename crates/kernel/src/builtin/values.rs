//! The values of the built-in traits on a record. They are base values, not fields of a type: any record of any type
//! holds them, a move keeps them, and they live apart from `fields`.

use serde::{Deserialize, Serialize};

use super::BuiltinTrait;

/// One value of a built-in trait; its name is what a refusal names and what `--set` may use for it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BuiltinValue {
    Scope,
    Assignee,
    #[serde(rename = "assignment_group")]
    Group,
    Due,
}

impl BuiltinValue {
    pub const ALL: [BuiltinValue; 4] = [
        BuiltinValue::Scope,
        BuiltinValue::Assignee,
        BuiltinValue::Group,
        BuiltinValue::Due,
    ];

    pub fn name(self) -> &'static str {
        match self {
            BuiltinValue::Scope => "scope",
            BuiltinValue::Assignee => "assignee",
            BuiltinValue::Group => "assignment_group",
            BuiltinValue::Due => "due",
        }
    }

    /// The value a name stands for, so a caller can let `--set assignee=…` set the built-in value.
    pub fn named(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|value| value.name() == name)
    }

    pub fn builtin_trait(self) -> BuiltinTrait {
        match self {
            BuiltinValue::Scope => BuiltinTrait::Scope,
            BuiltinValue::Assignee | BuiltinValue::Group => BuiltinTrait::Assignment,
            BuiltinValue::Due => BuiltinTrait::Due,
        }
    }
}

/// A record's built-in values; `due` is a time as datetime fields take it (jiff parses both). A missing key reads
/// as no value, so records written before 0.2 read as having none.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BuiltinValues {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scope: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub assignee: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub assignment_group: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub due: Option<String>,
}

impl BuiltinValues {
    pub fn get(&self, value: BuiltinValue) -> Option<&str> {
        match value {
            BuiltinValue::Scope => self.scope.as_deref(),
            BuiltinValue::Assignee => self.assignee.as_deref(),
            BuiltinValue::Group => self.assignment_group.as_deref(),
            BuiltinValue::Due => self.due.as_deref(),
        }
    }

    /// `None` clears the value.
    pub fn set(&mut self, value: BuiltinValue, text: Option<String>) {
        *self.slot(value) = text;
    }

    pub fn is_empty(&self) -> bool {
        BuiltinValue::ALL
            .into_iter()
            .all(|value| self.get(value).is_none())
    }

    /// Every value held, with its name.
    pub fn held(&self) -> impl Iterator<Item = (BuiltinValue, &str)> {
        BuiltinValue::ALL
            .into_iter()
            .filter_map(|value| Some((value, self.get(value)?)))
    }

    fn slot(&mut self, value: BuiltinValue) -> &mut Option<String> {
        match value {
            BuiltinValue::Scope => &mut self.scope,
            BuiltinValue::Assignee => &mut self.assignee,
            BuiltinValue::Group => &mut self.assignment_group,
            BuiltinValue::Due => &mut self.due,
        }
    }
}

/// Change a built-in value to a text; `None` clears it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BuiltinEdit {
    pub value: BuiltinValue,
    pub text: Option<String>,
}

impl BuiltinEdit {
    pub fn set(value: BuiltinValue, text: &str) -> Self {
        BuiltinEdit {
            value,
            text: Some(text.to_owned()),
        }
    }

    pub fn clear(value: BuiltinValue) -> Self {
        BuiltinEdit { value, text: None }
    }
}
