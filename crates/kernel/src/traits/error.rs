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

// Exception to the 20-line limit (clean-code rule 1): one match over every variant reads better than splitting it.
impl fmt::Display for TraitError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TraitError::UnknownTrait { key } => write!(formatter, "no trait \"{key}\""),
            TraitError::DuplicateKey { key } => write!(formatter, "trait \"{key}\" already exists"),
            TraitError::BaseTraitsAreFixed { key } => {
                write!(
                    formatter,
                    "\"{key}\" is a base trait; base traits are fixed"
                )
            }
            TraitError::FieldNameTaken { field, owner } => {
                write!(
                    formatter,
                    "field \"{field}\" already exists in trait \"{owner}\""
                )
            }
            TraitError::FieldRepeated { field } => {
                write!(
                    formatter,
                    "field \"{field}\" is declared twice in the trait"
                )
            }
            TraitError::EnumWithoutValues { field } => {
                write!(formatter, "enum field \"{field}\" declares no values")
            }
            TraitError::FieldRemovedOrRenamed { field } => {
                write!(formatter, "field \"{field}\" cannot be renamed or removed")
            }
            TraitError::FieldKindChanged { field, from, to } => {
                write!(
                    formatter,
                    "field \"{field}\" cannot change kind from {from} to {to}"
                )
            }
            TraitError::FieldDefinitionChanged { field } => {
                write!(
                    formatter,
                    "field \"{field}\" cannot be changed; only new fields are added"
                )
            }
            TraitError::RequiredFieldAdded { field } => {
                write!(
                    formatter,
                    "added field \"{field}\" cannot be required; existing records lack it"
                )
            }
        }
    }
}

impl std::error::Error for TraitError {}
