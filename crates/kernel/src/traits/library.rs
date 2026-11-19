//! The library itself: keeps ADR-005's rules whenever a trait is added, edited or removed.

use super::fields::{check_own_fields, check_plain_names, check_safe_field_edit, name_taken};
use super::{RemovalPlan, Trait, TraitEdit, TraitError, TraitOrigin};
use crate::field::FieldDefinition;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct TraitLibrary {
    traits: Vec<Trait>,
}

impl TraitLibrary {
    pub fn new() -> Self {
        TraitLibrary::default()
    }

    /// All traits, in the order they were added.
    pub fn traits(&self) -> &[Trait] {
        &self.traits
    }

    pub fn get(&self, key: &str) -> Option<&Trait> {
        self.traits.iter().find(|candidate| candidate.key == key)
    }

    /// Base traits come from the ITIL pack; the library only accepts them.
    pub fn add_base(&mut self, new_trait: Trait) -> Result<(), TraitError> {
        check_plain_names(&new_trait.fields)?;
        self.add(Trait {
            origin: TraitOrigin::Base,
            ..new_trait
        })
    }

    pub fn add_custom(&mut self, new_trait: Trait) -> Result<(), TraitError> {
        check_plain_names(&new_trait.fields)?;
        self.add(Trait {
            origin: TraitOrigin::Custom,
            ..new_trait
        })
    }

    /// Adds a trait read back from storage, or restored from its removal, keeping its `origin`. It keeps every
    /// rule of `add_custom` except plain field names, which apply to what is written now (ADR-011): a database
    /// written before that rule still opens.
    pub fn add_stored(&mut self, stored: Trait) -> Result<(), TraitError> {
        self.add(stored)
    }

    pub fn edit(&mut self, key: &str, edit: TraitEdit) -> Result<(), TraitError> {
        let edited = self.edited_copy(key, edit)?;
        let slot = self.slot(key)?;
        self.traits[slot] = edited;
        Ok(())
    }

    /// Reports what a removal would do; `using_types` are the keys of the types that use the trait.
    /// The plan's `rules` stay empty: `TypeCatalog::plan_removal` finds the `required_on` rules.
    pub fn plan_removal(
        &self,
        key: &str,
        using_types: &[String],
    ) -> Result<RemovalPlan, TraitError> {
        let removable = self.custom_trait(key)?;
        Ok(RemovalPlan {
            trait_key: removable.key.clone(),
            types: using_types.to_vec(),
            cleared_fields: removable
                .fields
                .iter()
                .map(|field| field.name.clone())
                .collect(),
            rules: Vec::new(),
        })
    }

    pub fn remove(&mut self, key: &str) -> Result<Trait, TraitError> {
        self.custom_trait(key)?;
        let slot = self.slot(key)?;
        Ok(self.traits.remove(slot))
    }

    fn add(&mut self, new_trait: Trait) -> Result<(), TraitError> {
        if self.get(&new_trait.key).is_some() {
            return Err(TraitError::DuplicateKey { key: new_trait.key });
        }
        check_own_fields(&new_trait.fields)?;
        check_exclusive(&new_trait)?;
        self.check_names_free(&new_trait.fields, None)?;
        self.traits.push(new_trait);
        Ok(())
    }

    fn edited_copy(&self, key: &str, edit: TraitEdit) -> Result<Trait, TraitError> {
        let current = self.custom_trait(key)?;
        let mut edited = current.clone();
        edited.name = edit.name.unwrap_or(edited.name);
        edited.description = edit.description.unwrap_or(edited.description);
        if let Some(fields) = edit.fields {
            self.check_field_edit(current, &fields)?;
            edited.fields = fields;
        }
        if edited != *current {
            edited.version = edited.version.saturating_add(1);
        }
        Ok(edited)
    }

    fn check_field_edit(
        &self,
        current: &Trait,
        fields: &[FieldDefinition],
    ) -> Result<(), TraitError> {
        check_own_fields(fields)?;
        check_safe_field_edit(&current.fields, fields)?;
        self.check_names_free(fields, Some(&current.key))
    }

    /// A field name may not exist in any trait other than `own_key`.
    fn check_names_free(
        &self,
        fields: &[FieldDefinition],
        own_key: Option<&str>,
    ) -> Result<(), TraitError> {
        for field in fields {
            let owner = self
                .traits
                .iter()
                .find(|other| Some(other.key.as_str()) != own_key && other.has_field(&field.name));
            if let Some(owner) = owner {
                return Err(name_taken(&field.name, &owner.key));
            }
        }
        Ok(())
    }

    fn custom_trait(&self, key: &str) -> Result<&Trait, TraitError> {
        let found = self.get(key).ok_or_else(|| TraitError::UnknownTrait {
            key: key.to_owned(),
        })?;
        if found.is_base() {
            return Err(TraitError::BaseTraitsAreFixed {
                key: key.to_owned(),
            });
        }
        Ok(found)
    }

    fn slot(&self, key: &str) -> Result<usize, TraitError> {
        self.traits
            .iter()
            .position(|candidate| candidate.key == key)
            .ok_or_else(|| TraitError::UnknownTrait {
                key: key.to_owned(),
            })
    }
}

/// No trait stored before 0.3 has a rule, so checking it on every add keeps old databases opening (ADR-011).
fn check_exclusive(new_trait: &Trait) -> Result<(), TraitError> {
    match &new_trait.exclusive {
        Some(rule) => rule.check(&new_trait.fields),
        None => Ok(()),
    }
}
