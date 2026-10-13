//! A checked query, in the terms storage needs: the states each type may be in, and how to read and compare each
//! value the query tests or sorts by.

use super::Operand;
use super::literal::Literal;

#[derive(Debug, Clone, PartialEq)]
pub struct QueryPlan {
    /// Only records of these types; empty means every type.
    pub types: Vec<String>,
    /// When given, only records in one of these states of their type (from the query's states and categories).
    pub states: Option<Vec<TypeState>>,
    pub conditions: Vec<PlannedCondition>,
    /// Each group holds when one of its conditions holds; no group is empty.
    pub any_of: Vec<Vec<PlannedCondition>>,
    pub tags: Vec<String>,
    pub title_contains: Option<String>,
    pub sort: Vec<PlannedSort>,
    pub limit: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypeState {
    pub type_key: String,
    pub state: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PlannedCondition {
    pub operand: Operand,
    /// The stored value is a datetime text, compared as `microseconds_since_epoch` gives it.
    pub as_instant: bool,
    /// The stored value is a list: `Eq` means one item is equal, `Ne` that none is.
    pub in_list: bool,
    pub test: PlannedTest,
}

#[derive(Debug, Clone, PartialEq)]
pub enum PlannedTest {
    Compare {
        comparison: Comparison,
        literal: Literal,
    },
    Empty,
    Present,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Comparison {
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
}

impl Comparison {
    /// `Lt`, `Le`, `Gt` and `Ge`: they need values with an order.
    pub fn is_ordering(self) -> bool {
        !matches!(self, Comparison::Eq | Comparison::Ne)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct PlannedSort {
    pub by: Operand,
    /// The stored value is a datetime text, sorted as `microseconds_since_epoch` gives it.
    pub as_instant: bool,
    pub descending: bool,
}
