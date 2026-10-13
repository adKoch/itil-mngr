//! "Me" in a query (REQ-002 §2.5, §2.6): a saved query says `me`, and who that is is known only when it runs.

use serde_json::Value;

use super::{Condition, Query, QueryError, Test};

impl Query {
    /// The query with every `me` test turned into `eq` with the user; refused when it tests me and nobody is named.
    pub fn resolve_me(&self, me: Option<&str>) -> Result<Query, QueryError> {
        if !self.tests_me() {
            return Ok(self.clone());
        }
        let user = me.ok_or(QueryError::MeNotSet)?;
        let mut resolved = self.clone();
        let groups = std::iter::once(&mut resolved.conditions).chain(&mut resolved.any_of);
        groups
            .flatten()
            .for_each(|condition| resolve_condition(condition, user));
        Ok(resolved)
    }

    /// Whether a condition, in `conditions` or in an `any_of` group, tests me.
    pub fn tests_me(&self) -> bool {
        let groups = std::iter::once(&self.conditions).chain(&self.any_of);
        groups.flatten().any(|condition| condition.test == Test::Me)
    }
}

fn resolve_condition(condition: &mut Condition, user: &str) {
    if condition.test == Test::Me {
        condition.test = Test::Eq(Value::String(user.to_owned()));
    }
}

#[cfg(test)]
mod tests;
