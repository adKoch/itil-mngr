//! The catalog of types: keeps key, prefix and own field names unique across types (ADR-004, ADR-005).

use crate::traits::TraitLibrary;

use super::rules::{check_own_field_names, check_prefix, check_required_on};
use super::{RecordType, TypeError};

#[derive(Debug, Clone, Default, PartialEq)]
pub struct TypeCatalog {
    types: Vec<RecordType>,
}

impl TypeCatalog {
    pub fn new() -> Self {
        TypeCatalog::default()
    }

    pub fn types(&self) -> &[RecordType] {
        &self.types
    }

    pub(super) fn types_mut(&mut self) -> &mut [RecordType] {
        &mut self.types
    }

    pub fn get(&self, key: &str) -> Option<&RecordType> {
        self.types.iter().find(|candidate| candidate.key == key)
    }

    pub fn add(
        &mut self,
        record_type: RecordType,
        library: &TraitLibrary,
    ) -> Result<(), TypeError> {
        self.check_identity_free(&record_type)?;
        check_prefix(&record_type.prefix)?;
        check_own_field_names(&record_type, library, &self.types)?;
        record_type.workflow.check()?;
        let fields = record_type.fields(library)?;
        check_required_on(&record_type, &fields)?;
        self.types.push(record_type);
        Ok(())
    }

    fn check_identity_free(&self, record_type: &RecordType) -> Result<(), TypeError> {
        if self.get(&record_type.key).is_some() {
            return Err(TypeError::DuplicateKey {
                key: record_type.key.clone(),
            });
        }
        if self
            .types
            .iter()
            .any(|other| other.prefix == record_type.prefix)
        {
            return Err(TypeError::DuplicatePrefix {
                prefix: record_type.prefix.clone(),
            });
        }
        Ok(())
    }
}
