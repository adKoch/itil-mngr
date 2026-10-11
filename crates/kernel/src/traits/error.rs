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
}

impl fmt::Display for TraitError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.message())
    }
}

// The message is spread over three matches so that none passes the function limits.
impl TraitError {
    fn message(&self) -> String {
        match self {
            TraitError::UnknownTrait { key } => format!("no trait \"{key}\""),
            TraitError::DuplicateKey { key } => format!("trait \"{key}\" already exists"),
            TraitError::BaseTraitsAreFixed { key } => {
                format!("\"{key}\" is a base trait; base traits are fixed")
            }
            _ => self.field_message(),
        }
    }

    fn field_message(&self) -> String {
        match self {
            TraitError::FieldNameTaken { field, owner } => {
                format!("field \"{field}\" already exists in trait \"{owner}\"")
            }
            TraitError::FieldNameTakenByType { field, type_key } => {
                format!("field \"{field}\" is already an own field of type \"{type_key}\"")
            }
            TraitError::FieldRepeated { field } => {
                format!("field \"{field}\" is declared twice in the trait")
            }
            TraitError::EnumWithoutValues { field } => {
                format!("enum field \"{field}\" declares no values")
            }
            _ => self.change_message(),
        }
    }

    fn change_message(&self) -> String {
        match self {
            TraitError::FieldRemovedOrRenamed { field } => {
                format!("field \"{field}\" cannot be renamed or removed")
            }
            TraitError::FieldKindChanged { field, from, to } => {
                format!("field \"{field}\" cannot change kind from {from} to {to}")
            }
            TraitError::FieldDefinitionChanged { field } => {
                format!("field \"{field}\" cannot be changed; only new fields are added")
            }
            TraitError::RequiredFieldAdded { field } => {
                format!("added field \"{field}\" cannot be required; existing records lack it")
            }
            _ => unreachable!("message and field_message handle the other variants"),
        }
    }
}

impl std::error::Error for TraitError {}
