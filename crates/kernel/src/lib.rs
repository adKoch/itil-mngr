//! The kernel: the metamodel's rules, free of IO (ADR-009).

mod builtin;
mod exclusive;
mod field;
#[cfg(test)]
mod fixtures;
mod people;
mod problem;
mod query;
mod records;
mod relations;
mod scopes;
mod time_display;
mod time_input;
mod traits;
mod types;
mod validation;
mod views;

pub use builtin::{AssignmentMoveRefused, moving_events_of, old_assignment_removal};
pub use builtin::{
    BuiltinEdit, BuiltinError, BuiltinMode, BuiltinModeChanged, BuiltinModes, BuiltinRules,
    BuiltinTrait, BuiltinValue, BuiltinValues, KnownNames,
};
pub use exclusive::ExclusiveWindow;
pub use field::{FieldDefinition, FieldKind};
pub use people::{Group, MemberAdded, People, PeopleError, User};
pub use problem::{Problem, Reason};
pub use query::{
    Comparison, Condition, Literal, Operand, PlannedCondition, PlannedSort, PlannedTest, Query,
    QueryError, QueryPlan, Running, Sort, Test, TypeState, microseconds_since_epoch,
};
pub use records::{FieldEdit, NewRecord, Record, RecordEdit, RecordError, RecordEvent, Schema};
pub use relations::{Link, LinkEvent, RelationError, RelationKind};
pub use scopes::{Scope, ScopeError, Scopes};
pub use time_display::{write_time, write_time_utc};
pub use time_input::{LocalNow, TimeInputError, read_duration, read_time};
pub use traits::{
    RESERVED_FIELD_NAMES, RemovalPlan, RequiredOnRule, Trait, TraitEdit, TraitError, TraitLibrary,
    TraitOrigin, TraitRemoval,
};
pub use types::{RecordType, StateCategory, Transition, TypeCatalog, TypeError, Workflow};
pub use validation::{FieldValues, validate};
pub use views::{View, ViewError, Views};
