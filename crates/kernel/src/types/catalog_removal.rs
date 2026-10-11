//! What removing a custom trait does to the types that use it (ADR-005).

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
        let using: Vec<&RecordType> = self.types().iter().filter(|t| t.uses_trait(key)).collect();
        let type_keys: Vec<String> = using.iter().map(|t| t.key.clone()).collect();
        let mut plan = library.plan_removal(key, &type_keys)?;
        if let Some(removable) = library.get(key) {
            plan.rules = using
                .iter()
                .flat_map(|t| rules_naming(t, removable))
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
}
