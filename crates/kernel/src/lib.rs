//! The kernel: the metamodel's rules, free of IO (ADR-009).

mod field;
#[cfg(test)]
mod fixtures;
mod problem;
mod records;
mod relations;
mod traits;
mod types;
mod validation;

pub use field::{FieldDefinition, FieldKind};
pub use problem::{Problem, Reason};
pub use records::{FieldEdit, NewRecord, Record, RecordEdit, RecordError, RecordEvent, Schema};
pub use relations::{Link, LinkEvent, RelationError, RelationKind};
pub use traits::{
    RESERVED_FIELD_NAMES, RemovalPlan, RequiredOnRule, Trait, TraitEdit, TraitError, TraitLibrary,
    TraitOrigin, TraitRemoval,
};
pub use types::{RecordType, StateCategory, Transition, TypeCatalog, TypeError, Workflow};
pub use validation::{FieldValues, validate};
