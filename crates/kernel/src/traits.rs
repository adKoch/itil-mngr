//! The trait library: base traits that never change and custom traits added at runtime (ADR-005).

mod edit;
mod error;
mod fields;
mod library;
mod removal;
mod reserved;
mod restore;

#[cfg(test)]
mod tests;

use serde::{Deserialize, Serialize};

use crate::exclusive::ExclusiveWindow;
use crate::field::FieldDefinition;

pub use edit::TraitEdit;
pub use error::TraitError;
pub(crate) use fields::check_own_fields;
pub use library::TraitLibrary;
pub use removal::{RemovalPlan, RequiredOnRule};
pub use reserved::RESERVED_FIELD_NAMES;
pub use restore::TraitRemoval;

/// Base traits ship with the tool; custom traits are added at runtime.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TraitOrigin {
    Base,
    Custom,
}

/// A named bundle of fields. The version starts at 1 and grows with every accepted edit.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Trait {
    pub key: String,
    pub name: String,
    #[serde(default)]
    pub description: String,
    pub version: u32,
    pub origin: TraitOrigin,
    pub fields: Vec<FieldDefinition>,
    /// Absent in traits stored before 0.3, and left out when written, so they read back unchanged (ADR-011).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exclusive: Option<ExclusiveWindow>,
}

impl Trait {
    /// A new trait is custom; the library marks the ones it accepts as base.
    pub fn new(key: &str, name: &str) -> Self {
        Trait {
            key: key.to_owned(),
            name: name.to_owned(),
            description: String::new(),
            version: 1,
            origin: TraitOrigin::Custom,
            fields: Vec::new(),
            exclusive: None,
        }
    }

    pub fn with_description(mut self, description: &str) -> Self {
        self.description = description.to_owned();
        self
    }

    pub fn with_field(mut self, field: FieldDefinition) -> Self {
        self.fields.push(field);
        self
    }

    pub fn with_exclusive(mut self, rule: ExclusiveWindow) -> Self {
        self.exclusive = Some(rule);
        self
    }

    pub fn is_base(&self) -> bool {
        self.origin == TraitOrigin::Base
    }

    pub(crate) fn has_field(&self, name: &str) -> bool {
        self.fields.iter().any(|field| field.name == name)
    }
}
