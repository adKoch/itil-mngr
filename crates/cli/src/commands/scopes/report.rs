//! How scopes are printed: the list, and the one just added.

use kernel::Scope;
use serde_json::{Value, json};

use crate::report::Report;

pub struct ScopeList {
    scopes: Vec<Scope>,
}

impl ScopeList {
    pub fn new(scopes: &[Scope]) -> Self {
        Self {
            scopes: scopes.to_vec(),
        }
    }
}

impl Report for ScopeList {
    fn human(&self) -> String {
        if self.scopes.is_empty() {
            return "no scopes".to_owned();
        }
        let lines: Vec<String> = self.scopes.iter().map(scope_line).collect();
        lines.join("\n")
    }

    /// Each scope as it is stored.
    fn json(&self) -> Value {
        json!({ "scopes": self.scopes })
    }
}

pub struct ScopeAdded {
    added: Scope,
}

impl ScopeAdded {
    pub fn new(added: Scope) -> Self {
        Self { added }
    }
}

impl Report for ScopeAdded {
    fn human(&self) -> String {
        format!("added scope {}", scope_line(&self.added))
    }

    /// The scope as it is stored.
    fn json(&self) -> Value {
        json!(self.added)
    }
}

fn scope_line(scope: &Scope) -> String {
    let line = format!("{}  {}", scope.key, scope.name);
    if scope.description.is_empty() {
        return line;
    }
    format!("{line}  ({})", scope.description)
}
