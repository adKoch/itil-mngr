//! The mapping file: which files become which itil types, and where their title, fields and links come from.

#[cfg(test)]
mod tests;

use std::collections::BTreeMap;
use std::path::Path;

use anyhow::Context;
use serde::Deserialize;

/// Read from TOML; unknown keys are refused, so a misspelt key is not silently ignored.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Mapping {
    /// The front-matter key holding a file's own id, which other files refer to.
    #[serde(default = "default_id_key")]
    pub id: String,
    /// The front-matter key holding the record's title.
    #[serde(default = "default_title_key")]
    pub title: String,
    /// Where a file without a title takes one from; without it such a file is refused (owner, 2026-10-12: 2a).
    pub title_fallback: Option<TitleFallback>,
    /// The front-matter key holding the status, which a type rule's `states` translates (2026-10-12: 3a).
    #[serde(default = "default_status_key")]
    pub status: String,
    /// Whether the Markdown body after the front matter becomes the record's description.
    #[serde(default)]
    pub description_from_body: bool,
    #[serde(default)]
    pub types: Vec<TypeRule>,
    /// Front-matter key to relation kind; the key's values are ids of other files.
    #[serde(default)]
    pub links: BTreeMap<String, String>,
}

/// `"heading"`: the first `# ` heading of the body; `"id"`: the file's own id.
#[derive(Debug, Deserialize, PartialEq, Eq, Clone, Copy)]
#[serde(rename_all = "snake_case")]
pub enum TitleFallback {
    Heading,
    Id,
}

/// Files whose id starts with `id_prefix` become records of `type_key`.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TypeRule {
    pub id_prefix: String,
    #[serde(rename = "type")]
    pub type_key: String,
    /// Front-matter key to the itil field it fills.
    #[serde(default)]
    pub fields: BTreeMap<String, String>,
    /// Status value to the itil state the record is moved to; without it the status is not carried over.
    #[serde(default)]
    pub states: BTreeMap<String, String>,
}

impl Mapping {
    pub fn read(path: &Path) -> anyhow::Result<Self> {
        let text = std::fs::read_to_string(path)
            .with_context(|| format!("cannot read the mapping file {}", path.display()))?;
        Self::parse(&text)
            .with_context(|| format!("cannot read the mapping file {}", path.display()))
    }

    pub fn parse(text: &str) -> anyhow::Result<Self> {
        Ok(toml::from_str(text)?)
    }

    /// The first rule whose prefix the id starts with: rules are tried in the file's order.
    pub fn type_for(&self, id: &str) -> Option<&TypeRule> {
        self.types
            .iter()
            .find(|rule| id.starts_with(&rule.id_prefix))
    }
}

fn default_id_key() -> String {
    "id".to_owned()
}

fn default_title_key() -> String {
    "title".to_owned()
}

fn default_status_key() -> String {
    "status".to_owned()
}
