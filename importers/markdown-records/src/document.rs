//! A Markdown file read as YAML front matter between `---` lines, and the body after it.

#[cfg(test)]
mod tests;

use serde_norway::{Mapping, Value};

pub struct Document {
    pub front_matter: Mapping,
    pub body: String,
}

impl Document {
    /// `Ok(None)` for a file without front matter: it is no record, so it is skipped, not refused.
    pub fn parse(text: &str) -> Result<Option<Self>, String> {
        let Some((yaml, body)) = split(text) else {
            return Ok(None);
        };
        let front_matter = parse_front_matter(yaml)?;
        Ok(Some(Self {
            front_matter,
            body: body.trim().to_owned(),
        }))
    }

    pub fn value(&self, key: &str) -> Option<&Value> {
        self.front_matter.get(key)
    }
}

/// The front matter and the body, when the text opens with a `---` line and a later `---` line closes it.
fn split(text: &str) -> Option<(&str, &str)> {
    let rest = text
        .strip_prefix("---\n")
        .or_else(|| text.strip_prefix("---\r\n"))?;
    let mut offset = 0;
    for line in rest.split_inclusive('\n') {
        if line.trim_end() == "---" {
            return Some((&rest[..offset], &rest[offset + line.len()..]));
        }
        offset += line.len();
    }
    None
}

fn parse_front_matter(yaml: &str) -> Result<Mapping, String> {
    let value: Value = serde_norway::from_str(yaml)
        .map_err(|error| format!("unreadable front matter: {error}"))?;
    match value {
        Value::Mapping(mapping) => Ok(mapping),
        Value::Null => Ok(Mapping::new()),
        _ => Err("the front matter is not a mapping of keys to values".to_owned()),
    }
}
