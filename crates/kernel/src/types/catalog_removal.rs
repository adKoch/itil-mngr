//! What adding, removing or restoring a trait does to the types (ADR-005).

use crate::field::FieldDefinition;
use crate::traits::{RemovalPlan, Trait, TraitError, TraitLibrary, TraitOrigin, TraitRemoval};

use super::rules::{reattach_rule, rules_naming};
use super::{RecordType, TypeCatalog};

impl TypeCatalog {
    /// The library's plan, completed with the types using the trait and the `required_on` rules
    /// that name its fields. Changes nothing.
    pub fn plan_removal(
        &self,
        key: &str,
        library: &TraitLibrary,
    ) -> Result<RemovalPlan, TraitError> {
        let using: Vec<&RecordType> = self
            .types()
            .iter()
            .filter(|candidate| candidate.uses_trait(key))
            .collect();
        let type_keys: Vec<String> = using
            .iter()
            .map(|using_type| using_type.key.clone())
            .collect();
        let mut plan = library.plan_removal(key, &type_keys)?;
        if let Some(removable) = library.get(key) {
            plan.rules = using
                .iter()
                .flat_map(|using_type| rules_naming(using_type, removable))
                .collect();
        }
        Ok(plan)
    }

    /// Run after the library removed the trait: the types stop using it and their rules drop its fields.
    pub fn detach_trait(&mut self, removed: &Trait) {
        for record_type in self.types_mut() {
            record_type.detach_trait(removed);
        }
    }

    /// A trait's fields may not use a name that a type has as an own field (ADR-005); the library
    /// only knows the other traits, so whoever adds or edits a trait asks the catalog too.
    pub fn check_trait_fields(&self, fields: &[FieldDefinition]) -> Result<(), TraitError> {
        for field in fields {
            if let Some(owner) = self.own_field_owner(&field.name) {
                return Err(TraitError::FieldNameTakenByType {
                    field: field.name.clone(),
                    type_key: owner.key.clone(),
                });
            }
        }
        Ok(())
    }

    fn own_field_owner(&self, name: &str) -> Option<&RecordType> {
        let has_it =
            |record_type: &&RecordType| record_type.own_fields.iter().any(|own| own.name == name);
        self.types().iter().find(has_it)
    }
}

impl TypeCatalog {
    /// What restoring would do: the removal's plan, limited to the types still in the catalog. Refuses
    /// what `restore_trait` refuses, and changes nothing.
    pub fn plan_restore(
        &self,
        removal: &TraitRemoval,
        library: &TraitLibrary,
    ) -> Result<RemovalPlan, TraitError> {
        let mut trial = library.clone();
        self.clone().restore_trait(removal, &mut trial)
    }

    /// Puts the removed trait back into the library at its version, and back into the types still present
    /// with the `required_on` rules it was taken out of. Refused, changing nothing, when the key or a field
    /// name has been taken since the removal. Returns the plan carried out. The trait keeps its stored field
    /// names, plain or not: a restore brings back what existed.
    pub fn restore_trait(
        &mut self,
        removal: &TraitRemoval,
        library: &mut TraitLibrary,
    ) -> Result<RemovalPlan, TraitError> {
        let removed = &removal.removed;
        if library.get(&removed.key).is_some() {
            return Err(TraitError::DuplicateKey {
                key: removed.key.clone(),
            });
        }
        self.check_trait_fields(&removed.fields)?;
        library.add_stored(Trait {
            origin: TraitOrigin::Custom,
            ..removed.clone()
        })?;
        let plan = self.present_part(&removal.plan);
        self.reattach(&plan);
        Ok(plan)
    }

    fn present_part(&self, plan: &RemovalPlan) -> RemovalPlan {
        let present = |type_key: &String| self.get(type_key).is_some();
        RemovalPlan {
            types: plan
                .types
                .iter()
                .filter(|key| present(key))
                .cloned()
                .collect(),
            rules: plan
                .rules
                .iter()
                .filter(|rule| present(&rule.type_key))
                .cloned()
                .collect(),
            ..plan.clone()
        }
    }

    fn reattach(&mut self, plan: &RemovalPlan) {
        for record_type in self.types_mut() {
            if plan.types.contains(&record_type.key) {
                record_type.trait_keys.push(plan.trait_key.clone());
            }
            let type_key = record_type.key.clone();
            let own_rules = plan.rules.iter().filter(|rule| rule.type_key == type_key);
            own_rules.for_each(|rule| reattach_rule(record_type, rule));
        }
    }
}
