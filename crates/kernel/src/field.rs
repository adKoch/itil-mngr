//! Field definitions: a field kind plus the checks declared for it (ADR-006).

use std::fmt;

use serde::{Deserialize, Serialize};

#[cfg(test)]
mod tests;

/// The fixed set of value kinds (ADR-005); a list holds items of one other kind.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FieldKind {
    Text,
    Markdown,
    Number,
    Bool,
    Datetime,
    Enum,
    UserReference,
    RecordReference,
    List(Box<FieldKind>),
}

impl fmt::Display for FieldKind {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FieldKind::List(item) => write!(formatter, "list of {item}"),
            FieldKind::Text => formatter.write_str("text"),
            FieldKind::Markdown => formatter.write_str("markdown"),
            FieldKind::Number => formatter.write_str("number"),
            FieldKind::Bool => formatter.write_str("bool"),
            FieldKind::Datetime => formatter.write_str("datetime"),
            FieldKind::Enum => formatter.write_str("enum"),
            FieldKind::UserReference => formatter.write_str("user reference"),
            FieldKind::RecordReference => formatter.write_str("record reference"),
        }
    }
}

/// A named field of one kind with its declared checks: `required`, `min`/`max`, `after`, enum values.
/// `required_on` (per state) belongs to types, not to fields.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FieldDefinition {
    pub name: String,
    pub kind: FieldKind,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub required: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max: Option<f64>,
    /// The name of a datetime field this one must come strictly after.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
    /// The allowed values of an enum field (or of the items of a list of enum).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub values: Vec<String>,
}

impl FieldDefinition {
    pub fn new(name: &str, kind: FieldKind) -> Self {
        FieldDefinition {
            name: name.to_owned(),
            kind,
            required: false,
            min: None,
            max: None,
            after: None,
            values: Vec::new(),
        }
    }

    pub fn required(mut self) -> Self {
        self.required = true;
        self
    }

    pub fn with_min(mut self, min: f64) -> Self {
        self.min = Some(min);
        self
    }

    pub fn with_max(mut self, max: f64) -> Self {
        self.max = Some(max);
        self
    }

    pub fn after(mut self, other_field: &str) -> Self {
        self.after = Some(other_field.to_owned());
        self
    }

    pub fn with_values(mut self, values: &[&str]) -> Self {
        self.values = values.iter().map(|value| (*value).to_owned()).collect();
        self
    }

    /// Lowercase ASCII letters, digits and underscores, starting with a letter, so the name works unquoted in
    /// JSON paths, index names and `--set name=value`. Checked when a definition is written, not when read back.
    pub(crate) fn has_plain_name(&self) -> bool {
        let mut letters = self.name.chars();
        let plain =
            |letter: char| letter.is_ascii_lowercase() || letter.is_ascii_digit() || letter == '_';
        letters
            .next()
            .is_some_and(|first| first.is_ascii_lowercase())
            && letters.all(plain)
    }
}
