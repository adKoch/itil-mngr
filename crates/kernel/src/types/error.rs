//! Why a type is refused.

use std::fmt;

use crate::traits::TraitError;

#[derive(Debug, Clone, PartialEq)]
pub enum TypeError {
    DuplicateKey {
        key: String,
    },
    DuplicatePrefix {
        prefix: String,
    },
    InvalidPrefix {
        prefix: String,
    },
    UnknownTrait {
        key: String,
    },
    TraitRepeated {
        key: String,
    },
    /// An own field that repeats a name or declares an enum without values.
    OwnField(TraitError),
    FieldNameTaken {
        field: String,
        owner: String,
    },
    WorkflowWithoutStates,
    StateRepeated {
        state: String,
    },
    UnknownState {
        state: String,
    },
    UnknownRequiredField {
        state: String,
        field: String,
    },
    StateWithoutCategory {
        state: String,
    },
    UnknownCategory {
        state: String,
        category: String,
    },
    UnknownType {
        key: String,
    },
    TraitAlreadyUsed {
        type_key: String,
        trait_key: String,
    },
}

impl fmt::Display for TypeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.message())
    }
}

impl TypeError {
    // Every variant is listed, with no catch-all arm, so a new variant fails to compile until it has a message.
    fn message(&self) -> String {
        match self {
            TypeError::DuplicateKey { key } => format!("type \"{key}\" already exists"),
            TypeError::DuplicatePrefix { prefix } => duplicate_prefix(prefix),
            TypeError::InvalidPrefix { prefix } => invalid_prefix(prefix),
            TypeError::UnknownTrait { key } => format!("no trait \"{key}\" in the library"),
            TypeError::TraitRepeated { key } => format!("trait \"{key}\" is used twice"),
            TypeError::OwnField(cause) => format!("own field: {cause}"),
            TypeError::FieldNameTaken { field, owner } => field_taken(field, owner),
            TypeError::WorkflowWithoutStates => "the workflow has no states".to_owned(),
            TypeError::StateRepeated { state } => format!("state \"{state}\" is declared twice"),
            TypeError::UnknownState { state } => format!("no state \"{state}\" in the workflow"),
            TypeError::UnknownRequiredField { state, field } => unknown_required(state, field),
            TypeError::StateWithoutCategory { state } => without_category(state),
            TypeError::UnknownCategory { state, category } => unknown_category(state, category),
            TypeError::UnknownType { key } => format!("no type \"{key}\""),
            TypeError::TraitAlreadyUsed {
                type_key,
                trait_key,
            } => format!("type \"{type_key}\" already uses trait \"{trait_key}\""),
        }
    }
}

fn duplicate_prefix(prefix: &str) -> String {
    format!("prefix \"{prefix}\" belongs to another type")
}

fn invalid_prefix(prefix: &str) -> String {
    format!("prefix \"{prefix}\" must be capital letters A-Z")
}

fn field_taken(field: &str, owner: &str) -> String {
    format!("field \"{field}\" already exists in {owner}")
}

fn unknown_required(state: &str, field: &str) -> String {
    format!("required on \"{state}\": the type has no field \"{field}\"")
}

fn without_category(state: &str) -> String {
    format!("state \"{state}\" has no category (new, active, waiting, done or cancelled)")
}

fn unknown_category(state: &str, category: &str) -> String {
    format!(
        "state \"{state}\": no category \"{category}\" (new, active, waiting, done or cancelled)"
    )
}

impl std::error::Error for TypeError {}
