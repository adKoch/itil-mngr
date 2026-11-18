//! Record queries (REQ-002 §2.2): which records to find, in which order, how many. The kernel checks a query
//! against the types and turns it into a `QueryPlan`; storage answers the plan in the database.

mod bounds;
mod error;
mod literal;
mod plan;
mod reach;
mod relative;
mod resolve;
mod test_plan;

#[cfg(test)]
mod tests;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::builtin::BuiltinValue;
use crate::traits::TraitLibrary;
use crate::types::{StateCategory, TypeCatalog};

pub use error::QueryError;
pub use literal::{Literal, microseconds_since_epoch};
pub use plan::{Comparison, PlannedCondition, PlannedSort, PlannedTest, QueryPlan, TypeState};
pub use resolve::Running;

/// Every part narrows the records: a list of types, states or categories matches any of them, every condition and
/// every tag must hold, and so must one condition of each `any_of` group. Records come in key order unless `sort`
/// says otherwise; key order breaks ties. `Query::plan` bounds the number of each part (`bounds.rs`).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Query {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub types: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub states: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub categories: Vec<StateCategory>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub conditions: Vec<Condition>,
    /// Each group holds when at least one of its conditions holds: `priority <= 2 or impact = 1`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub any_of: Vec<Vec<Condition>>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
    /// Text the title contains; case is ignored for ASCII letters.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title_contains: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sort: Vec<Sort>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
}

/// A test on one value of a record.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Condition {
    pub on: Operand,
    pub test: Test,
}

/// A value of a record a query can test or sort by: a field of its type, a built-in value or a base time.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Operand {
    Field(String),
    Builtin(BuiltinValue),
    Created,
    Updated,
}

/// Comparisons take a value of the operand's kind; `lt`, `le`, `gt` and `ge` need a number or a datetime, and on a
/// list `eq` means "holds the item" and `ne` "does not hold it". `ne` also matches a record without a value.
/// `me` is `eq` with the user who runs the command, and `my_groups` "equal to one of the groups that user is a member
/// of"; a value `{"now": "-24h"}` of `lt`, `le`, `gt` or `ge` is a time relative to when the query runs.
/// `Query::resolve` puts all three in before the query is planned.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Test {
    Eq(Value),
    Ne(Value),
    Lt(Value),
    Le(Value),
    Gt(Value),
    Ge(Value),
    Empty,
    Present,
    Me,
    MyGroups,
}

/// Records without a value of the operand come last in either direction.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sort {
    pub by: Operand,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub descending: bool,
}

impl Query {
    pub fn new() -> Self {
        Query::default()
    }

    /// Checks the query against the types and the traits they use, naming the first part they refuse.
    pub fn plan(
        &self,
        catalog: &TypeCatalog,
        library: &TraitLibrary,
    ) -> Result<QueryPlan, QueryError> {
        bounds::check_bounds(self)?;
        reach::plan(self, catalog, library)
    }

    pub fn of_type(mut self, type_key: &str) -> Self {
        self.types.push(type_key.to_owned());
        self
    }

    pub fn in_state(mut self, state: &str) -> Self {
        self.states.push(state.to_owned());
        self
    }

    pub fn in_category(mut self, category: StateCategory) -> Self {
        self.categories.push(category);
        self
    }

    pub fn with(mut self, on: Operand, test: Test) -> Self {
        self.conditions.push(Condition { on, test });
        self
    }

    /// Adds a group of conditions of which at least one must hold.
    pub fn with_any(mut self, conditions: Vec<Condition>) -> Self {
        self.any_of.push(conditions);
        self
    }

    pub fn tagged(mut self, tag: &str) -> Self {
        self.tags.push(tag.to_owned());
        self
    }

    pub fn title_containing(mut self, text: &str) -> Self {
        self.title_contains = Some(text.to_owned());
        self
    }

    pub fn sorted_by(mut self, by: Operand) -> Self {
        let descending = false;
        self.sort.push(Sort { by, descending });
        self
    }

    pub fn sorted_descending_by(mut self, by: Operand) -> Self {
        let descending = true;
        self.sort.push(Sort { by, descending });
        self
    }

    pub fn limited_to(mut self, limit: u32) -> Self {
        self.limit = Some(limit);
        self
    }
}

impl Operand {
    pub fn field(name: &str) -> Self {
        Operand::Field(name.to_owned())
    }

    /// The name a refusal gives: the field's, the built-in value's, or the base field's.
    pub fn name(&self) -> &str {
        match self {
            Operand::Field(name) => name,
            Operand::Builtin(value) => value.name(),
            Operand::Created => "created_at",
            Operand::Updated => "updated_at",
        }
    }
}
