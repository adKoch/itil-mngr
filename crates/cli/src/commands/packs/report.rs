//! What `itil pack export` and `itil pack import` print.

use std::path::Path;

use serde_json::{Value, json};
use storage::{Imported, Pack, PackKeys};

use crate::report::Report;

/// The file written and the keys it holds.
pub struct Exported {
    path: String,
    keys: PackKeys,
}

impl Exported {
    pub fn new(path: &Path, pack: &Pack) -> Self {
        let keys = PackKeys {
            traits: pack
                .traits
                .iter()
                .map(|written| written.key.clone())
                .collect(),
            types: pack
                .types
                .iter()
                .map(|written| written.key.clone())
                .collect(),
        };
        Self {
            path: path.display().to_string(),
            keys,
        }
    }
}

impl Report for Exported {
    fn human(&self) -> String {
        format!(
            "exported {} traits and {} types to {}",
            self.keys.traits.len(),
            self.keys.types.len(),
            self.path
        )
    }

    fn json(&self) -> Value {
        json!({ "path": self.path, "traits": self.keys.traits, "types": self.keys.types })
    }
}

/// What an import added and what it skipped as unchanged.
pub struct ImportOutcome(pub Imported);

impl Report for ImportOutcome {
    fn human(&self) -> String {
        let lines = [
            key_lines("added", &self.0.added),
            key_lines("unchanged", &self.0.unchanged),
        ]
        .concat();
        if lines.is_empty() {
            return "the file holds no traits and no types; nothing changed".to_owned();
        }
        lines.join("\n")
    }

    fn json(&self) -> Value {
        json!({ "added": keys_json(&self.0.added), "unchanged": keys_json(&self.0.unchanged) })
    }
}

fn key_lines(outcome: &str, keys: &PackKeys) -> Vec<String> {
    let traits = keys
        .traits
        .iter()
        .map(|key| format!("{outcome} trait {key}"));
    let types = keys.types.iter().map(|key| format!("{outcome} type {key}"));
    traits.chain(types).collect()
}

fn keys_json(keys: &PackKeys) -> Value {
    json!({ "traits": keys.traits, "types": keys.types })
}
