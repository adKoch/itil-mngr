//! Scopes as data (REQ-002 §2.1): the names a record's built-in scope value may take. The list only grows in 0.2;
//! enforcing scopes by tokens comes with the server in 0.3.

use std::fmt;

use serde::{Deserialize, Serialize};

#[cfg(test)]
mod tests;

/// A scope: its key is the value records hold, its name is for people.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Scope {
    pub key: String,
    pub name: String,
    #[serde(default)]
    pub description: String,
}

impl Scope {
    /// The kind of the schema event that adds a scope; its payload is the scope.
    pub const ADDED: &'static str = "scope_added";

    pub fn new(key: &str, name: &str) -> Self {
        Scope {
            key: key.to_owned(),
            name: name.to_owned(),
            description: String::new(),
        }
    }

    pub fn with_description(mut self, description: &str) -> Self {
        self.description = description.to_owned();
        self
    }
}

/// The scopes of a database, in the order added.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Scopes {
    scopes: Vec<Scope>,
}

impl Scopes {
    pub fn new() -> Self {
        Scopes::default()
    }

    pub fn scopes(&self) -> &[Scope] {
        &self.scopes
    }

    pub fn get(&self, key: &str) -> Option<&Scope> {
        self.scopes.iter().find(|scope| scope.key == key)
    }

    /// Accepts a scope whose key is one word not in use and whose name is not blank; returns it as kept.
    pub fn add(&mut self, scope: Scope) -> Result<&Scope, ScopeError> {
        check(&scope)?;
        if self.get(&scope.key).is_some() {
            return Err(ScopeError::KeyInUse { key: scope.key });
        }
        self.scopes.push(scope);
        Ok(&self.scopes[self.scopes.len() - 1])
    }
}

fn check(scope: &Scope) -> Result<(), ScopeError> {
    if scope.key.trim().is_empty() {
        return Err(ScopeError::BlankKey);
    }
    if scope.key.chars().any(char::is_whitespace) {
        return Err(ScopeError::KeyWithSpace {
            key: scope.key.clone(),
        });
    }
    if scope.name.trim().is_empty() {
        return Err(ScopeError::BlankName {
            key: scope.key.clone(),
        });
    }
    Ok(())
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScopeError {
    KeyInUse {
        key: String,
    },
    BlankKey,
    /// A record's scope value is matched whole, so a key is one word.
    KeyWithSpace {
        key: String,
    },
    BlankName {
        key: String,
    },
}

impl fmt::Display for ScopeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ScopeError::KeyInUse { key } => write!(formatter, "scope \"{key}\" already exists"),
            ScopeError::BlankKey => write!(formatter, "a scope key cannot be blank"),
            ScopeError::KeyWithSpace { key } => {
                write!(formatter, "scope key \"{key}\" cannot hold spaces")
            }
            ScopeError::BlankName { key } => write!(formatter, "scope \"{key}\" needs a name"),
        }
    }
}

impl std::error::Error for ScopeError {}
