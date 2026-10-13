//! Types: a prefix, a workflow, the traits a kind of record uses, own fields and `required_on` rules (ADR-004, ADR-006).

mod catalog;
mod catalog_removal;
mod error;
mod rules;
mod workflow;

#[cfg(test)]
mod tests;

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::field::FieldDefinition;
use crate::traits::{Trait, TraitLibrary};

pub use catalog::TypeCatalog;
pub use error::TypeError;
pub use workflow::{StateCategory, Transition, Workflow};

/// A kind of record. The fields a record may carry are the fields of `trait_keys` plus `own_fields`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RecordType {
    pub key: String,
    pub name: String,
    pub prefix: String,
    #[serde(default)]
    pub trait_keys: Vec<String>,
    #[serde(default)]
    pub own_fields: Vec<FieldDefinition>,
    pub workflow: Workflow,
    /// State name to the field names that must have a value in that state.
    #[serde(default)]
    pub required_on: BTreeMap<String, Vec<String>>,
}

impl RecordType {
    pub fn new(key: &str, name: &str, prefix: &str, workflow: Workflow) -> Self {
        RecordType {
            key: key.to_owned(),
            name: name.to_owned(),
            prefix: prefix.to_owned(),
            trait_keys: Vec::new(),
            own_fields: Vec::new(),
            workflow,
            required_on: BTreeMap::new(),
        }
    }

    pub fn with_trait(mut self, trait_key: &str) -> Self {
        self.trait_keys.push(trait_key.to_owned());
        self
    }

    pub fn with_field(mut self, field: FieldDefinition) -> Self {
        self.own_fields.push(field);
        self
    }

    pub fn requiring_on(mut self, state: &str, field_names: &[&str]) -> Self {
        let names = field_names.iter().map(|name| (*name).to_owned());
        self.required_on
            .entry(state.to_owned())
            .or_default()
            .extend(names);
        self
    }

    /// The key of a record of this type (ADR-004): the prefix and the record's number.
    pub fn key_of(&self, number: u64) -> String {
        format!("{}-{number}", self.prefix)
    }

    pub fn uses_trait(&self, trait_key: &str) -> bool {
        self.trait_keys.iter().any(|key| key == trait_key)
    }

    /// Takes the trait, its fields and the `required_on` entries naming them off the type (ADR-005).
    pub fn detach_trait(&mut self, removed: &Trait) {
        rules::detach_trait(self, removed);
    }

    /// The fields of every trait the type uses, then its own fields.
    pub fn fields(&self, library: &TraitLibrary) -> Result<Vec<FieldDefinition>, TypeError> {
        let mut fields = rules::trait_fields(self, library)?;
        fields.extend(self.own_fields.iter().cloned());
        Ok(fields)
    }
}
