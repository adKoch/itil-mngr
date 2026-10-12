//! Relations: named links between two records (ADR-004). The kinds are a fixed set in 0.1.

mod error;
mod event;
mod kind;

#[cfg(test)]
mod tests;

use serde::{Deserialize, Serialize};

pub use error::RelationError;
pub use event::LinkEvent;
pub use kind::RelationKind;

/// A relation from one record to another; both ends are record ids (ADR-010), never keys.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Link {
    pub source: String,
    pub kind: RelationKind,
    pub target: String,
}

impl Link {
    pub fn new(source: &str, kind: RelationKind, target: &str) -> Self {
        Link {
            source: source.to_owned(),
            kind,
            target: target.to_owned(),
        }
    }

    /// Accepts the link unless it joins a record to itself or `existing` (the links the source already
    /// has) holds it. The event is logged on the source record.
    pub fn add_to(self, existing: &[Link], at: &str) -> Result<LinkEvent, RelationError> {
        if self.source == self.target {
            return Err(RelationError::LinkToSelf);
        }
        if existing.contains(&self) {
            return Err(RelationError::AlreadyLinked);
        }
        Ok(LinkEvent::added(self, at))
    }

    /// Accepts the removal of a link that `existing` holds.
    pub fn remove_from(self, existing: &[Link], at: &str) -> Result<LinkEvent, RelationError> {
        if !existing.contains(&self) {
            return Err(RelationError::NotLinked);
        }
        Ok(LinkEvent::removed(self, at))
    }
}
