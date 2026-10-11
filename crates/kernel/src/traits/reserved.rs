//! The field names of the base record, which no trait or type may declare (ADR-004, ADR-005).

use super::TraitError;

/// The base record's own fields. Record JSON nests trait fields apart from them, but one name must mean one field.
pub const RESERVED_FIELD_NAMES: [&str; 10] = [
    "id",
    "key",
    "type",
    "number",
    "title",
    "description",
    "state",
    "created_at",
    "updated_at",
    "tags",
];

pub fn check_not_reserved(name: &str) -> Result<(), TraitError> {
    if RESERVED_FIELD_NAMES.contains(&name) {
        return Err(TraitError::FieldNameReserved {
            field: name.to_owned(),
        });
    }
    Ok(())
}
