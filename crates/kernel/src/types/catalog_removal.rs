//! What adding or removing a trait does to the types (ADR-005).

use crate::field::FieldDefinition;
use crate::traits::{RemovalPlan, Trait, TraitError, TraitLibrary};

use super::rules::rules_naming;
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
