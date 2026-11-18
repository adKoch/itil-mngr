//! Why the library refuses a change.

use std::fmt;

use crate::field::FieldKind;

#[derive(Debug, Clone, PartialEq)]
pub enum TraitError {
    UnknownTrait {
        key: String,
    },
    DuplicateKey {
        key: String,
    },
    BaseTraitsAreFixed {
        key: String,
    },
    /// A restore of a trait whose removal the event log does not hold (ADR-005).
    NeverRemoved {
        key: String,
    },
    /// A field name that the base record already has (ADR-004, ADR-005).
    FieldNameReserved {
        field: String,
    },
    /// A name outside lowercase letters, digits and underscores, or not starting with a letter; queries, indexes
    /// and `--set` could not name it (REQ-002). Checked on write only.
    FieldNameNotPlain {
        field: String,
    },
    FieldNameTaken {
        field: String,
        owner: String,
    },
    /// A trait field name that one of the types already has as an own field (ADR-005).
    FieldNameTakenByType {
        field: String,
        type_key: String,
    },
    FieldRepeated {
        field: String,
    },
    EnumWithoutValues {
        field: String,
    },
    /// A `min` or `max` that is NaN or infinite; storage could not read it back (ADR-011).
    LimitNotFinite {
        field: String,
        check: &'static str,
    },
    FieldRemovedOrRenamed {
        field: String,
    },
    FieldKindChanged {
        field: String,
        from: FieldKind,
        to: FieldKind,
    },
    FieldDefinitionChanged {
        field: String,
    },
    RequiredFieldAdded {
        field: String,
    },
    /// An exclusive window rule (REQ-003) naming no key field.
    ExclusiveWithoutKey,
    /// An exclusive window rule naming a field the trait does not have.
    ExclusiveFieldUnknown {
        field: String,
    },
    /// An exclusive window whose start or end is not a datetime field.
    ExclusiveWindowNotDatetime {
        field: String,
        kind: FieldKind,
    },
    /// An exclusive window starting and ending at the same field: every window would be empty.
    ExclusiveWindowEmpty {
        field: String,
    },
}

impl fmt::Display for TraitError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.message())
    }
}

impl TraitError {
    // Every variant is listed, with no catch-all arm, so a new variant fails to compile until it has a message.
    fn message(&self) -> String {
        match self {
            TraitError::UnknownTrait { key } => format!("no trait \"{key}\""),
            TraitError::DuplicateKey { key } => format!("trait \"{key}\" already exists"),
            TraitError::BaseTraitsAreFixed { key } => base_trait_fixed(key),
            TraitError::NeverRemoved { key } => never_removed(key),
            TraitError::FieldNameReserved { field } => field_reserved(field),
            TraitError::FieldNameNotPlain { field } => field_not_plain(field),
            TraitError::FieldNameTaken { field, owner } => field_taken(field, owner),
            TraitError::FieldNameTakenByType { field, type_key } => {
                field_taken_by_type(field, type_key)
            }
            TraitError::FieldRepeated { field } => field_repeated(field),
            TraitError::EnumWithoutValues { field } => enum_without_values(field),
            TraitError::LimitNotFinite { field, check } => limit_not_finite(field, check),
            TraitError::FieldRemovedOrRenamed { field } => field_removed(field),
            TraitError::FieldKindChanged { field, from, to } => kind_changed(field, from, to),
            TraitError::FieldDefinitionChanged { field } => definition_changed(field),
            TraitError::RequiredFieldAdded { field } => required_added(field),
            TraitError::ExclusiveWithoutKey => exclusive_without_key(),
            TraitError::ExclusiveFieldUnknown { field } => exclusive_field_unknown(field),
            TraitError::ExclusiveWindowNotDatetime { field, kind } => {
                exclusive_not_datetime(field, kind)
            }
            TraitError::ExclusiveWindowEmpty { field } => exclusive_window_empty(field),
        }
    }
}

fn base_trait_fixed(key: &str) -> String {
    format!("\"{key}\" is a base trait; base traits are fixed")
}

fn never_removed(key: &str) -> String {
    format!("trait \"{key}\" has no removal to undo")
}

fn field_reserved(field: &str) -> String {
    format!("field \"{field}\" belongs to the base record; choose another name")
}

fn field_not_plain(field: &str) -> String {
    format!(
        "field \"{field}\": a field name is lowercase letters, digits and underscores, starting with a letter"
    )
}

fn field_taken(field: &str, owner: &str) -> String {
    format!("field \"{field}\" already exists in trait \"{owner}\"")
}

fn field_taken_by_type(field: &str, type_key: &str) -> String {
    format!("field \"{field}\" is already an own field of type \"{type_key}\"")
}

fn field_repeated(field: &str) -> String {
    format!("field \"{field}\" is declared twice in the trait")
}

fn enum_without_values(field: &str) -> String {
    format!("enum field \"{field}\" declares no values")
}

fn limit_not_finite(field: &str, check: &str) -> String {
    format!("field \"{field}\": {check} must be a finite number")
}

fn field_removed(field: &str) -> String {
    format!("field \"{field}\" cannot be renamed or removed")
}

fn kind_changed(field: &str, from: &FieldKind, to: &FieldKind) -> String {
    format!("field \"{field}\" cannot change kind from {from} to {to}")
}

fn definition_changed(field: &str) -> String {
    format!("field \"{field}\" cannot be changed; only new fields are added")
}

fn required_added(field: &str) -> String {
    format!("added field \"{field}\" cannot be required; existing records lack it")
}

fn exclusive_without_key() -> String {
    "exclusive window: the rule names no key field (`on`)".to_owned()
}

fn exclusive_field_unknown(field: &str) -> String {
    format!("exclusive window: field \"{field}\" is not a field of the trait")
}

fn exclusive_not_datetime(field: &str, kind: &FieldKind) -> String {
    format!("exclusive window: field \"{field}\" is {kind}; start and end must be datetime fields")
}

fn exclusive_window_empty(field: &str) -> String {
    format!("exclusive window: start and end are both field \"{field}\"; they must differ")
}

impl std::error::Error for TraitError {}
