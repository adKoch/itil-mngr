//! The kernel: the metamodel's rules, free of IO (ADR-009).

mod field;
mod problem;
mod traits;
mod validation;

pub use field::{FieldDefinition, FieldKind};
pub use problem::{Problem, Reason};
pub use traits::{RemovalPlan, Trait, TraitEdit, TraitError, TraitLibrary, TraitOrigin};
pub use validation::{FieldValues, validate};
