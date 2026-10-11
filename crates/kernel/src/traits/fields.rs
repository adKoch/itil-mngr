//! Rules on the fields of one trait: unique names, usable enums, and which changes are safe.

use crate::field::{FieldDefinition, FieldKind};

use super::TraitError;

/// The first problem in a trait's own field list: a repeated name or an enum without values.
pub fn check_own_fields(fields: &[FieldDefinition]) -> Result<(), TraitError> {
    for (position, field) in fields.iter().enumerate() {
        if fields[..position]
            .iter()
            .any(|earlier| earlier.name == field.name)
        {
            return Err(name_taken(&field.name, "this trait"));
        }
        check_enum_has_values(field)?;
    }
    Ok(())
}

pub fn name_taken(field: &str, owner: &str) -> TraitError {
    TraitError::FieldNameTaken {
        field: field.to_owned(),
        owner: owner.to_owned(),
    }
}

/// Every existing field must stay, with its name and kind; anything else is unsafe for stored records.
pub fn check_existing_fields_kept(
    current: &[FieldDefinition],
    edited: &[FieldDefinition],
) -> Result<(), TraitError> {
    for field in current {
        let kept = edited.iter().find(|candidate| candidate.name == field.name);
        let Some(kept) = kept else {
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

fn holds_enum(kind: &FieldKind) -> bool {
    match kind {
        FieldKind::Enum => true,
        FieldKind::List(item) => holds_enum(item),
        _ => false,
    }
}
