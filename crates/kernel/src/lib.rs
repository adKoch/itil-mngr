//! The kernel: the metamodel's rules, free of IO (ADR-009).

mod field;
#[cfg(test)]
mod fixtures;
mod problem;
mod records;
mod traits;
mod types;
mod validation;

pub use field::{FieldDefinition, FieldKind};
pub use problem::{Problem, Reason};
pub use records::{FieldEdit, NewRecord, Record, RecordError, RecordEvent, Schema};
pub use traits::{
    RemovalPlan, RequiredOnRule, Trait, TraitEdit, TraitError, TraitLibrary, TraitOrigin,
};
pub use types::{RecordType, Transition, TypeCatalog, TypeError, Workflow};
pub use validation::{FieldValues, validate};
