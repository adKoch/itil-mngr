//! What `itil link` prints.

use serde_json::{Value, json};
use storage::{Database, RecordLinks, RelatedRecord, StorageError};

use super::LinkArgs;
use crate::report::Report;

/// A link that was added or removed, named by the keys of its records.
pub struct LinkChanged {
    change: &'static str,
    source: String,
    kind: String,
    target: String,
}

impl LinkChanged {
    pub fn added(database: &Database, link: &LinkArgs) -> Result<Self, StorageError> {
        Self::new("added", database, link)
    }

    pub fn removed(database: &Database, link: &LinkArgs) -> Result<Self, StorageError> {
        Self::new("removed", database, link)
    }

    fn new(
        change: &'static str,
        database: &Database,
        link: &LinkArgs,
    ) -> Result<Self, StorageError> {
        Ok(LinkChanged {
            change,
            source: database.record(&link.source)?.key,
            kind: link.kind.clone(),
            target: database.record(&link.target)?.key,
        })
    }
}

impl Report for LinkChanged {
    fn human(&self) -> String {
        format!(
            "link {}: {} {} {}",
            self.change, self.source, self.kind, self.target
        )
    }

    fn json(&self) -> Value {
        json!({
            "change": self.change,
            "source": self.source,
            "kind": self.kind,
            "target": self.target,
        })
    }
}

/// The links of one record, both directions.
pub struct LinksListed {
    key: String,
    links: RecordLinks,
}

impl LinksListed {
    pub fn new(key: &str, links: RecordLinks) -> Self {
        LinksListed {
            key: key.to_owned(),
            links,
        }
    }
}

impl Report for LinksListed {
    fn human(&self) -> String {
        format!(
            "{}\noutgoing:\n{}\nincoming:\n{}",
            self.key,
            human_lines(&self.links.outgoing),
            human_lines(&self.links.incoming)
        )
    }

    fn json(&self) -> Value {
        json!({
            "record": self.key,
            "outgoing": json_entries(&self.links.outgoing),
            "incoming": json_entries(&self.links.incoming),
        })
    }
}

fn human_lines(related: &[RelatedRecord]) -> String {
    if related.is_empty() {
        return "  (none)".to_owned();
    }
    let lines: Vec<String> = related
        .iter()
        .map(|other| format!("  {} {}", other.kind, other.key))
        .collect();
    lines.join("\n")
}

fn json_entries(related: &[RelatedRecord]) -> Vec<Value> {
    let entry = |other: &RelatedRecord| json!({ "kind": other.kind.name(), "key": other.key, "id": other.id });
    related.iter().map(entry).collect()
}
