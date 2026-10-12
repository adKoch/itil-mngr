//! A Markdown file read as YAML front matter between `---` lines, and the body after it.

mod front_matter;
#[cfg(test)]
mod tests;

use serde_norway::{Mapping, Value};

use front_matter::FrontMatter;

pub struct Document {
    pub front_matter: Mapping,
    /// The file's line numbers that were not valid YAML and were read as the text after their first `: `.
    pub loose_lines: Vec<usize>,
    pub body: String,
}

impl Document {
    /// `Ok(None)` for a file without front matter: it is no record, so it is skipped, not refused.
    pub fn parse(text: &str) -> Result<Option<Self>, String> {
        let Some((yaml, body)) = split(text) else {
            return Ok(None);
        };
        let front_matter = FrontMatter::parse(yaml)?;
        Ok(Some(Self {
            front_matter: front_matter.mapping,
            loose_lines: front_matter.loose_lines,
            body: body.trim().to_owned(),
        }))
    }

    pub fn value(&self, key: &str) -> Option<&Value> {
        self.front_matter.get(key)
    }

    /// The text of the body's first `# ` heading, when it has any.
    pub fn first_heading(&self) -> Option<String> {
        let heading = lines_outside_fences(&self.body)
            .into_iter()
            .find_map(|line| line.strip_prefix("# "))?
            .trim();
        (!heading.is_empty()).then(|| heading.to_owned())
    }
}

/// The lines outside fenced code blocks: there `# ` opens a shell comment, not a heading.
fn lines_outside_fences(body: &str) -> Vec<&str> {
    let mut open_fence = None;
    let mut outside = Vec::new();
    for line in body.lines() {
        match (open_fence, fence_marker(line)) {
            (None, Some(marker)) => open_fence = Some(marker),
            (Some(open), Some(marker)) if marker == open => open_fence = None,
            (None, None) => outside.push(line),
            _ => {}
        }
    }
    outside
}

/// The marker a fence line opens or closes with; a block opened by one is closed only by the same.
fn fence_marker(line: &str) -> Option<&'static str> {
    let text = line.trim_start();
    ["```", "~~~"]
        .into_iter()
        .find(|marker| text.starts_with(marker))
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
