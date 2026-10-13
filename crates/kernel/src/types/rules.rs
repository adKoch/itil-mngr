//! The rules a type must keep before the catalog accepts it (ADR-004, ADR-005).

use crate::field::FieldDefinition;
use crate::traits::{RequiredOnRule, Trait, TraitError, TraitLibrary, check_own_fields};

use super::{RecordType, TypeError};

pub fn check_prefix(prefix: &str) -> Result<(), TypeError> {
    if !prefix.is_empty() && prefix.chars().all(|letter| letter.is_ascii_uppercase()) {
        return Ok(());
    }
    Err(TypeError::InvalidPrefix {
        prefix: prefix.to_owned(),
    })
}

/// The fields of the type's traits; a trait missing from the library, or used twice, is an error.
pub fn trait_fields(
    record_type: &RecordType,
    library: &TraitLibrary,
) -> Result<Vec<FieldDefinition>, TypeError> {
    let mut fields = Vec::new();
    for (position, key) in record_type.trait_keys.iter().enumerate() {
        if record_type.trait_keys[..position].contains(key) {
            return Err(TypeError::TraitRepeated { key: key.clone() });
        }
        let used = library
            .get(key)
            .ok_or_else(|| TypeError::UnknownTrait { key: key.clone() })?;
        fields.extend(used.fields.iter().cloned());
    }
    Ok(fields)
}

/// Own field names are plain (`FieldDefinition::has_plain_name`); checked only for a type being written.
pub fn check_plain_own_field_names(record_type: &RecordType) -> Result<(), TypeError> {
    match record_type
        .own_fields
        .iter()
        .find(|field| !field.has_plain_name())
    {
        Some(field) => Err(TypeError::OwnField(TraitError::FieldNameNotPlain {
            field: field.name.clone(),
        })),
        None => Ok(()),
    }
}

/// Own fields are valid, and their names are free in every trait and in the other types' own fields.
pub fn check_own_field_names(
    record_type: &RecordType,
    library: &TraitLibrary,
    other_types: &[RecordType],
) -> Result<(), TypeError> {
    check_own_fields(&record_type.own_fields).map_err(TypeError::OwnField)?;
    for field in &record_type.own_fields {
        if let Some(owner) = owner_of(&field.name, library, other_types) {
            return Err(TypeError::FieldNameTaken {
                field: field.name.clone(),
                owner,
            });
        }
    }
    Ok(())
}

fn owner_of(name: &str, library: &TraitLibrary, other_types: &[RecordType]) -> Option<String> {
    let in_trait = library
        .traits()
        .iter()
        .find(|candidate| candidate.fields.iter().any(|field| field.name == name))
        .map(|candidate| format!("trait \"{}\"", candidate.key));
    in_trait.or_else(|| {
        other_types
            .iter()
            .find(|other| other.own_fields.iter().any(|field| field.name == name))
            .map(|other| format!("type \"{}\"", other.key))
    })
}

/// The type's `required_on` rules that name fields of the trait.
pub fn rules_naming(record_type: &RecordType, removed: &Trait) -> Vec<RequiredOnRule> {
    let rule = |(state, names): (&String, &Vec<String>)| {
        let fields: Vec<String> = names
            .iter()
            .filter(|name| removed.has_field(name))
            .cloned()
            .collect();
        (!fields.is_empty()).then(|| RequiredOnRule {
            type_key: record_type.key.clone(),
            state: state.clone(),
            fields,
        })
    };
    record_type.required_on.iter().filter_map(rule).collect()
}

/// The trait and its fields are gone from the type, and from its `required_on` rules (ADR-005).
pub fn detach_trait(record_type: &mut RecordType, removed: &Trait) {
    record_type.trait_keys.retain(|key| *key != removed.key);
    for names in record_type.required_on.values_mut() {
        names.retain(|name| !removed.has_field(name));
    }
    record_type.required_on.retain(|_, names| !names.is_empty());
}

/// Puts a rule that a trait removal took out back into the type's `required_on` (ADR-005).
pub fn reattach_rule(record_type: &mut RecordType, rule: &RequiredOnRule) {
    let names = record_type
        .required_on
        .entry(rule.state.clone())
        .or_default();
    for field in &rule.fields {
        if !names.contains(field) {
            names.push(field.clone());
        }
    }
}

/// `required_on` names known states and fields the type has.
pub fn check_required_on(
    record_type: &RecordType,
    fields: &[FieldDefinition],
) -> Result<(), TypeError> {
    for (state, names) in &record_type.required_on {
        record_type.workflow.check_known(state)?;
        if let Some(missing) = names
            .iter()
            .find(|name| !fields.iter().any(|field| &field.name == *name))
        {
            return Err(TypeError::UnknownRequiredField {
                state: state.clone(),
                field: missing.clone(),
            });
        }
    }
    Ok(())
}
