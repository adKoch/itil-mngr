//! The link changes the kernel accepts, as events of the source record (ADR-006).

use serde::{Deserialize, Serialize};

use super::{Link, RelationKind};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "event", rename_all = "snake_case", deny_unknown_fields)]
pub enum LinkEvent {
    LinkAdded {
        id: String,
        kind: RelationKind,
        target: String,
        at: String,
    },
    LinkRemoved {
        id: String,
        kind: RelationKind,
        target: String,
        at: String,
    },
}

impl LinkEvent {
    /// The event kinds as stored, so the record's own event reader can leave them out.
    pub const KINDS: [&'static str; 2] = ["link_added", "link_removed"];

    pub(super) fn added(link: Link, at: &str) -> Self {
        LinkEvent::LinkAdded {
            id: link.source,
            kind: link.kind,
            target: link.target,
            at: at.to_owned(),
        }
    }

    pub(super) fn removed(link: Link, at: &str) -> Self {
        LinkEvent::LinkRemoved {
            id: link.source,
            kind: link.kind,
            target: link.target,
            at: at.to_owned(),
        }
    }

    pub fn kind(&self) -> &'static str {
        match self {
            LinkEvent::LinkAdded { .. } => Self::KINDS[0],
            LinkEvent::LinkRemoved { .. } => Self::KINDS[1],
        }
    }

    pub fn at(&self) -> &str {
        match self {
            LinkEvent::LinkAdded { at, .. } | LinkEvent::LinkRemoved { at, .. } => at,
        }
    }
}
