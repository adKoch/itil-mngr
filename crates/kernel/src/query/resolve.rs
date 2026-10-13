//! What a saved query means for whoever runs it, and when (REQ-002 §2.5, §2.6): `me`, `my_groups` and times
//! relative to now are known only when it runs, so they are put in before the query is planned.

use jiff::Timestamp;
use serde_json::Value;

use super::relative::{is_relative, time_relative_to};
use super::{Condition, Query, QueryError, Test};

/// Who runs a query and when. The caller gives it; the kernel reads neither the clock nor the groups (ADR-008).
#[derive(Debug, Clone, PartialEq)]
pub struct Running {
    /// The user who runs the query; `None` when nobody is named.
    pub me: Option<String>,
    /// The keys of the groups me is a member of.
    pub groups: Vec<String>,
    pub now: Timestamp,
}

/// An `any_of` group as it runs; `None` when `my_groups` left it without alternatives, so it holds for no record.
type ResolvedGroup = Option<Vec<Condition>>;

impl Query {
    /// The query as it runs: every `me` becomes `eq` with the user, every `my_groups` an `any_of` group with one
    /// `eq` per group of me, and every time relative to now that time. Refused when it tests me and nobody is
    /// named, or when a time relative to now cannot be read or is tested with `eq` or `ne`. When me is in no group,
    /// a `my_groups` that must hold holds for no record, and the query is limited to none.
    pub fn resolve(&self, running: &Running) -> Result<Query, QueryError> {
        let resolver = Resolver::for_query(self, running)?;
        let groups_of_me = self
            .conditions
            .iter()
            .filter(|condition| condition.test == Test::MyGroups);
        let groups_of_me = groups_of_me.map(|condition| resolver.alternatives(condition));
        let given = self.any_of.iter().map(|group| resolver.group(group));
        let given: Vec<ResolvedGroup> = given.collect::<Result<_, _>>()?;
        let groups: Vec<ResolvedGroup> = groups_of_me.chain(given).collect();
        let mut resolved = self.clone();
        resolved.conditions = resolver.conditions(&self.conditions)?;
        resolved.any_of = groups.iter().flatten().cloned().collect();
        if groups.iter().any(Option::is_none) {
            resolved.limit = Some(0);
        }
        Ok(resolved)
    }

    /// Whether a condition, in `conditions` or in an `any_of` group, tests me or me's groups.
    pub fn tests_me(&self) -> bool {
        let groups = std::iter::once(&self.conditions).chain(&self.any_of);
        groups
            .flatten()
            .any(|condition| matches!(condition.test, Test::Me | Test::MyGroups))
    }
}

struct Resolver<'r> {
    me: &'r str,
    groups: &'r [String],
    now: Timestamp,
}

impl<'r> Resolver<'r> {
    /// Refused when the query tests me and nobody is named.
    fn for_query(query: &Query, running: &'r Running) -> Result<Self, QueryError> {
        let me = running.me.as_deref();
        if query.tests_me() && me.is_none() {
            return Err(QueryError::MeNotSet);
        }
        Ok(Resolver {
            me: me.unwrap_or_default(),
            groups: &running.groups,
            now: running.now,
        })
    }

    /// The conditions that must hold, without `my_groups`: each of those becomes an `any_of` group.
    fn conditions(&self, conditions: &[Condition]) -> Result<Vec<Condition>, QueryError> {
        let plain = conditions
            .iter()
            .filter(|condition| condition.test != Test::MyGroups);
        plain.map(|condition| self.condition(condition)).collect()
    }

    /// A group of alternatives, each `my_groups` among them spread into one alternative per group of me. A group
    /// given empty stays empty, and planning refuses it.
    fn group(&self, group: &[Condition]) -> Result<ResolvedGroup, QueryError> {
        let mut alternatives = Vec::new();
        for condition in group {
            match condition.test {
                Test::MyGroups => {
                    alternatives.extend(self.alternatives(condition).into_iter().flatten())
                }
                _ => alternatives.push(self.condition(condition)?),
            }
        }
        let emptied = !group.is_empty() && alternatives.is_empty();
        Ok((!emptied).then_some(alternatives))
    }

    /// `my_groups` as one `eq` per group of me; `None` when me is in no group.
    fn alternatives(&self, condition: &Condition) -> ResolvedGroup {
        let equal = |group: &String| Condition {
            on: condition.on.clone(),
            test: Test::Eq(Value::String(group.clone())),
        };
        let alternatives: Vec<Condition> = self.groups.iter().map(equal).collect();
        (!alternatives.is_empty()).then_some(alternatives)
    }

    fn condition(&self, condition: &Condition) -> Result<Condition, QueryError> {
        let test = match &condition.test {
            Test::Me => Test::Eq(Value::String(self.me.to_owned())),
            Test::Eq(value) | Test::Ne(value) if is_relative(value) => {
                let operand = condition.on.name().to_owned();
                return Err(QueryError::RelativeEquality { operand });
            }
            Test::Lt(value) => Test::Lt(self.value(condition, value)?),
            Test::Le(value) => Test::Le(self.value(condition, value)?),
            Test::Gt(value) => Test::Gt(self.value(condition, value)?),
            Test::Ge(value) => Test::Ge(self.value(condition, value)?),
            other => other.clone(),
        };
        let on = condition.on.clone();
        Ok(Condition { on, test })
    }

    /// The value, or the time it says relative to now.
    fn value(&self, condition: &Condition, value: &Value) -> Result<Value, QueryError> {
        if !is_relative(value) {
            return Ok(value.clone());
        }
        let unreadable = || QueryError::UnreadableRelativeTime {
            operand: condition.on.name().to_owned(),
            given: value.to_string(),
        };
        let time = time_relative_to(value, self.now).ok_or_else(unreadable)?;
        Ok(Value::String(time))
    }
}

#[cfg(test)]
mod tests;
