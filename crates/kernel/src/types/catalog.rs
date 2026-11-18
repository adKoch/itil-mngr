//! The catalog of types: keeps key, prefix and own field names unique across types (ADR-004, ADR-005).

use crate::traits::{Trait, TraitLibrary};

use super::rules::{
    check_own_field_names, check_plain_own_field_names, check_prefix, check_required_on,
};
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
        check_plain_own_field_names(&record_type)?;
        self.add_stored(record_type, library)
    }

    /// Adds a type read back from storage. It keeps every rule of `add` except plain own field names, which
    /// apply to what is written now (ADR-011): a database written before that rule still opens.
    pub fn add_stored(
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

    /// Adds a library trait to a type the catalog holds (REQ-002 §2.8). Refused, changing nothing, when
    /// the type or the trait is unknown, the type already uses the trait, or a field of the trait has a
    /// name the type already has. Records are not checked: a required field is checked on their next change.
    pub fn add_trait_to_type(
        &mut self,
        type_key: &str,
        trait_key: &str,
        library: &TraitLibrary,
    ) -> Result<&RecordType, TypeError> {
        let slot = self.slot_of(type_key)?;
        let edited = with_trait(&self.types[slot], trait_key, library)?;
        self.types[slot] = edited;
        Ok(&self.types[slot])
    }

    fn slot_of(&self, type_key: &str) -> Result<usize, TypeError> {
        self.types
            .iter()
            .position(|candidate| candidate.key == type_key)
            .ok_or_else(|| TypeError::UnknownType {
                key: type_key.to_owned(),
            })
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

/// A copy of the type that also uses the trait; field names stay unique within the type (ADR-005).
fn with_trait(
    current: &RecordType,
    trait_key: &str,
    library: &TraitLibrary,
) -> Result<RecordType, TypeError> {
    if current.uses_trait(trait_key) {
        return Err(TypeError::TraitAlreadyUsed {
            type_key: current.key.clone(),
            trait_key: trait_key.to_owned(),
        });
    }
    let added = library
        .get(trait_key)
        .ok_or_else(|| TypeError::UnknownTrait {
            key: trait_key.to_owned(),
        })?;
    check_names_free_in(current, added, library)?;
    let mut edited = current.clone();
    edited.trait_keys.push(trait_key.to_owned());
    Ok(edited)
}

fn check_names_free_in(
    current: &RecordType,
    added: &Trait,
    library: &TraitLibrary,
) -> Result<(), TypeError> {
    let fields = current.fields(library)?;
    let taken = |name: &str| fields.iter().any(|field| field.name == name);
    match added.fields.iter().find(|field| taken(&field.name)) {
        Some(clash) => Err(TypeError::FieldNameTaken {
            field: clash.name.clone(),
            owner: format!("type \"{}\"", current.key),
        }),
        None => Ok(()),
    }
}
