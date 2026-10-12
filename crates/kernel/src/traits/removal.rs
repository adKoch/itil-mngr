//! The impact of removing a custom trait, reported before anything is removed (ADR-005).

use serde::{Deserialize, Serialize};

/// A `required_on` rule of a type that names fields of the trait; the removal takes them out of it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RequiredOnRule {
    pub type_key: String,
    pub state: String,
    pub fields: Vec<String>,
}

/// Which types use the trait, which fields are cleared from their records and which workflow rules
/// name those fields. The library fills in the fields; the type catalog adds the rules and
/// storage (TSK-006) the record counts.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RemovalPlan {
    pub trait_key: String,
    pub types: Vec<String>,
    pub cleared_fields: Vec<String>,
    pub rules: Vec<RequiredOnRule>,
}
