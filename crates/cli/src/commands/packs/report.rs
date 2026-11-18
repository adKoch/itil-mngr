//! What `itil pack export` and `itil pack import` print.

use std::path::Path;

use serde_json::{Value, json};
use storage::{Imported, PackKeys};

use super::file::Setup;
use crate::report::Report;

/// The file written and the keys it holds.
pub struct Exported {
    path: String,
    keys: PackKeys,
}

impl Exported {
    pub fn new(path: &Path, setup: &Setup) -> Self {
        let keys = PackKeys {
            traits: keys_of(&setup.pack.traits, |written| &written.key),
            types: keys_of(&setup.pack.types, |written| &written.key),
            views: keys_of(&setup.views, |written| &written.key),
        };
        Self {
            path: path.display().to_string(),
            keys,
        }
    }
}

fn keys_of<T>(items: &[T], key: impl Fn(&T) -> &String) -> Vec<String> {
    items.iter().map(|item| key(item).clone()).collect()
}

impl Report for Exported {
    fn human(&self) -> String {
        let PackKeys {
            traits,
            types,
            views,
        } = &self.keys;
        format!(
            "exported {} traits, {} types and {} views to {}",
            traits.len(),
            types.len(),
            views.len(),
            self.path
        )
    }

    fn json(&self) -> Value {
        let keys = &self.keys;
        json!({ "path": self.path, "traits": keys.traits, "types": keys.types, "views": keys.views })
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
            return "the file holds no traits, types or views; nothing changed".to_owned();
        }
        lines.join("\n")
    }

    fn json(&self) -> Value {
        json!({ "added": keys_json(&self.0.added), "unchanged": keys_json(&self.0.unchanged) })
    }
}

fn key_lines(outcome: &str, keys: &PackKeys) -> Vec<String> {
    let kinds = [
        ("trait", &keys.traits),
        ("type", &keys.types),
        ("view", &keys.views),
    ];
    kinds
        .into_iter()
        .flat_map(|(kind, keys)| {
            keys.iter()
                .map(move |key| format!("{outcome} {kind} {key}"))
        })
        .collect()
}

fn keys_json(keys: &PackKeys) -> Value {
    json!({ "traits": keys.traits, "types": keys.types, "views": keys.views })
}
