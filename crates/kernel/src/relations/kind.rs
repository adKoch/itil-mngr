use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

use super::RelationError;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RelationKind {
    CausedBy,
    Resolves,
    DependsOn,
    Affects,
    Duplicates,
    RelatesTo,
}

impl RelationKind {
    pub const ALL: [RelationKind; 6] = [
        RelationKind::CausedBy,
        RelationKind::Resolves,
        RelationKind::DependsOn,
        RelationKind::Affects,
        RelationKind::Duplicates,
        RelationKind::RelatesTo,
    ];

    /// The name used on the command line and in stored data.
    pub fn name(self) -> &'static str {
        match self {
            RelationKind::CausedBy => "caused_by",
            RelationKind::Resolves => "resolves",
            RelationKind::DependsOn => "depends_on",
            RelationKind::Affects => "affects",
            RelationKind::Duplicates => "duplicates",
            RelationKind::RelatesTo => "relates_to",
        }
    }
}

impl fmt::Display for RelationKind {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.name())
    }
}

impl FromStr for RelationKind {
    type Err = RelationError;

    fn from_str(name: &str) -> Result<Self, Self::Err> {
        let known = RelationKind::ALL
            .into_iter()
            .find(|kind| kind.name() == name);
        known.ok_or_else(|| RelationError::UnknownKind(name.to_owned()))
    }
}
