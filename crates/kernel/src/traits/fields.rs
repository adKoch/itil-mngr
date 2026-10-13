//! Rules on the fields of one trait: unique names, usable enums, and which changes are safe (ADR-005).

use crate::field::{FieldDefinition, FieldKind};

use super::TraitError;
use super::reserved::check_not_reserved;

/// The first problem in a trait's own field list: a reserved or repeated name, an enum without values, or a
/// `min`/`max` that is not a finite number.
pub fn check_own_fields(fields: &[FieldDefinition]) -> Result<(), TraitError> {
    for (position, field) in fields.iter().enumerate() {
        check_not_reserved(&field.name)?;
        if fields[..position]
            .iter()
            .any(|earlier| earlier.name == field.name)
        {
            return Err(TraitError::FieldRepeated {
                field: field.name.clone(),
            });
        }
        check_enum_has_values(field)?;
        check_limits_are_finite(field)?;
    }
    Ok(())
}

/// Every name is plain (`FieldDefinition::has_plain_name`). Only definitions being written are checked:
/// a stored one reads back with the name it was written with (ADR-011).
pub fn check_plain_names(fields: &[FieldDefinition]) -> Result<(), TraitError> {
    match fields.iter().find(|field| !field.has_plain_name()) {
        Some(field) => Err(TraitError::FieldNameNotPlain {
            field: field.name.clone(),
        }),
        None => Ok(()),
    }
}

pub fn name_taken(field: &str, owner: &str) -> TraitError {
    TraitError::FieldNameTaken {
        field: field.to_owned(),
        owner: owner.to_owned(),
    }
}

/// Only adding a field is a safe change to the fields: stored records stay valid. Existing fields stay exactly
/// as they are, and an added field may not be required, because existing records do not have it. Only an
/// added field's name must be plain, so a trait stored with another name can still be edited.
pub fn check_safe_field_edit(
    current: &[FieldDefinition],
    edited: &[FieldDefinition],
) -> Result<(), TraitError> {
    for field in current {
        check_field_unchanged(field, edited)?;
    }
    let added: Vec<FieldDefinition> = edited
        .iter()
        .filter(|field| !current.iter().any(|existing| existing.name == field.name))
        .cloned()
        .collect();
    check_plain_names(&added)?;
    added.iter().try_for_each(check_added_field_optional)
}

fn check_field_unchanged(
    field: &FieldDefinition,
    edited: &[FieldDefinition],
) -> Result<(), TraitError> {
    let Some(kept) = edited.iter().find(|candidate| candidate.name == field.name) else {
        return Err(TraitError::FieldRemovedOrRenamed {
            field: field.name.clone(),
        });
    };
    if kept.kind != field.kind {
        return Err(TraitError::FieldKindChanged {
            field: field.name.clone(),
            from: field.kind.clone(),
            to: kept.kind.clone(),
        });
    }
    if kept != field {
        return Err(TraitError::FieldDefinitionChanged {
            field: field.name.clone(),
        });
    }
    Ok(())
}

fn check_added_field_optional(field: &FieldDefinition) -> Result<(), TraitError> {
    if field.required {
        return Err(TraitError::RequiredFieldAdded {
            field: field.name.clone(),
        });
    }
    Ok(())
}

// A definition that can never accept a value is refused early (validation would reject every value).
fn check_enum_has_values(field: &FieldDefinition) -> Result<(), TraitError> {
    if holds_enum(&field.kind) && field.values.is_empty() {
        return Err(TraitError::EnumWithoutValues {
            field: field.name.clone(),
        });
    }
    Ok(())
}

// Storage writes a non-finite float as JSON null, so it would be lost; ADR-011 rule 3 refuses it on write.
fn check_limits_are_finite(field: &FieldDefinition) -> Result<(), TraitError> {
    for (check, limit) in [("min", field.min), ("max", field.max)] {
        if limit.is_some_and(|value| !value.is_finite()) {
            return Err(TraitError::LimitNotFinite {
                field: field.name.clone(),
                check,
            });
        }
    }
    Ok(())
}

fn holds_enum(kind: &FieldKind) -> bool {
    match kind {
        FieldKind::Enum => true,
        FieldKind::List(item) => holds_enum(item),
        _ => false,
    }
}
