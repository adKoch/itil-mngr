//! The impact of removing a custom trait, reported before anything is removed (ADR-005).

/// Which types use the trait and which fields are cleared from their records.
/// Record counts per type are added by storage (TSK-006).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemovalPlan {
    pub trait_key: String,
    pub types: Vec<String>,
    pub cleared_fields: Vec<String>,
}
