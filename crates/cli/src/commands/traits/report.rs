//! How traits are printed: a list of them and the detail of one.

use kernel::{ExclusiveWindow, FieldDefinition, Trait, TraitOrigin};
use serde_json::{Value, json};

use crate::report::Report;

pub struct TraitList {
    traits: Vec<Trait>,
}

impl TraitList {
    pub fn new(traits: &[Trait]) -> Self {
        Self {
            traits: traits.to_vec(),
        }
    }
}

impl Report for TraitList {
    fn human(&self) -> String {
        if self.traits.is_empty() {
            return "no traits".to_owned();
        }
        let lines: Vec<String> = self
            .traits
            .iter()
            .map(|listed| {
                let origin = origin_word(listed.origin);
                format!("{}  {}  ({origin})", listed.key, listed.name)
            })
            .collect();
        lines.join("\n")
    }

    fn json(&self) -> Value {
        let listed: Vec<Value> = self
            .traits
            .iter()
            .map(|each| {
                json!({
                    "key": each.key,
                    "name": each.name,
                    "origin": origin_word(each.origin),
                    "version": each.version,
                })
            })
            .collect();
        json!({ "traits": listed })
    }
}

pub struct TraitDetail {
    shown: Trait,
}

impl TraitDetail {
    pub fn new(shown: &Trait) -> Self {
        Self {
            shown: shown.clone(),
        }
    }
}

impl Report for TraitDetail {
    fn human(&self) -> String {
        let shown = &self.shown;
        let origin = origin_word(shown.origin);
        let mut lines = vec![format!(
            "{} ({}), {origin}, version {}",
            shown.key, shown.name, shown.version
        )];
        if !shown.description.is_empty() {
            lines.push(shown.description.clone());
        }
        lines.extend(shown.fields.iter().map(field_line));
        lines.extend(shown.exclusive.as_ref().map(exclusive_line));
        lines.join("\n")
    }

    /// The trait as it is stored.
    fn json(&self) -> Value {
        json!(self.shown)
    }
}

fn origin_word(origin: TraitOrigin) -> &'static str {
    match origin {
        TraitOrigin::Base => "base",
        TraitOrigin::Custom => "custom",
    }
}

fn field_line(field: &FieldDefinition) -> String {
    let mut parts = vec![field.kind.to_string()];
    if field.required {
        parts.push("required".to_owned());
    }
    if let Some(min) = field.min {
        parts.push(format!("min {min}"));
    }
    if let Some(max) = field.max {
        parts.push(format!("max {max}"));
    }
    if let Some(after) = &field.after {
        parts.push(format!("after {after}"));
    }
    if !field.values.is_empty() {
        parts.push(format!("values {}", field.values.join(", ")));
    }
    format!("  {}: {}", field.name, parts.join("; "))
}

/// The rule in words, e.g. "exclusive: no two open records with the same resource overlap from start to end".
fn exclusive_line(rule: &ExclusiveWindow) -> String {
    format!(
        "  exclusive: no two open records with the same {} overlap from {} to {}",
        rule.on.join(" and "),
        rule.start,
        rule.end
    )
}
