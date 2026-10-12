//! The YAML between the `---` lines, read leniently: a line that is not valid YAML keeps the text after its first
//! `: ` as its value, and its line number is kept so the output can say so (owner, 2026-10-12: 1a).

#[cfg(test)]
mod tests;

use serde_norway::{Mapping, Value};

/// The front matter's first line is the file's second, after the opening `---`.
const FIRST_LINE_NUMBER: usize = 2;

#[derive(Default)]
pub struct FrontMatter {
    pub mapping: Mapping,
    /// The file's line numbers whose value is the text after the first `: `, in file order.
    pub loose_lines: Vec<usize>,
}

impl FrontMatter {
    /// Strict YAML first; only when that fails is each top-level entry read on its own.
    pub fn parse(yaml: &str) -> Result<Self, String> {
        match serde_norway::from_str::<Value>(yaml) {
            Ok(value) => strict(value),
            Err(error) => {
                parse_by_entry(yaml).ok_or_else(|| format!("unreadable front matter: {error}"))
            }
        }
    }

    /// `None` when the entry cannot be read even leniently, or repeats a key.
    fn add(&mut self, entry: &Entry) -> Option<()> {
        match serde_norway::from_str::<Value>(&entry.text) {
            Ok(Value::Null) => Some(()),
            Ok(Value::Mapping(mapping)) => mapping
                .into_iter()
                .try_for_each(|(key, value)| self.insert(key, value)),
            Ok(_) => None,
            Err(_) => self.add_loose(entry),
        }
    }

    fn add_loose(&mut self, entry: &Entry) -> Option<()> {
        let (key, value) = entry.loose_key_and_value()?;
        self.loose_lines.push(entry.line_number);
        self.insert(Value::String(key), Value::String(value))
    }

    fn insert(&mut self, key: Value, value: Value) -> Option<()> {
        match self.mapping.insert(key, value) {
            None => Some(()),
            Some(_) => None,
        }
    }
}

fn strict(value: Value) -> Result<FrontMatter, String> {
    match value {
        Value::Mapping(mapping) => Ok(FrontMatter {
            mapping,
            loose_lines: Vec::new(),
        }),
        Value::Null => Ok(FrontMatter::default()),
        _ => Err("the front matter is not a mapping of keys to values".to_owned()),
    }
}

fn parse_by_entry(yaml: &str) -> Option<FrontMatter> {
    let mut front_matter = FrontMatter::default();
    for entry in entries(yaml) {
        front_matter.add(&entry)?;
    }
    Some(front_matter)
}

/// One top-level key with the indented, list or comment lines that follow it.
struct Entry {
    line_number: usize,
    first_line: String,
    text: String,
    /// Whether a line after the first holds more than blanks or a comment.
    continues: bool,
}

impl Entry {
    fn starting(index: usize, line: &str) -> Self {
        Self {
            line_number: FIRST_LINE_NUMBER + index,
            first_line: line.to_owned(),
            text: line.to_owned(),
            continues: false,
        }
    }

    fn push(&mut self, line: &str) {
        self.text.push('\n');
        self.text.push_str(line);
        self.continues |= !is_blank_or_comment(line);
    }

    /// Only a single line is read loosely: a value spread over lines has no one "text after the first `: `".
    fn loose_key_and_value(&self) -> Option<(String, String)> {
        if self.continues {
            return None;
        }
        let (key, value) = self.first_line.split_once(": ")?;
        let key = key.trim();
        (!key.is_empty()).then(|| (key.to_owned(), value.trim().to_owned()))
    }
}

fn entries(yaml: &str) -> Vec<Entry> {
    let mut found: Vec<Entry> = Vec::new();
    for (index, line) in yaml.lines().enumerate() {
        match found.last_mut() {
            Some(entry) if !starts_entry(line) => entry.push(line),
            _ => found.push(Entry::starting(index, line)),
        }
    }
    found
}

/// A top-level key starts at the line's first column; indented, list, blank and comment lines go with the key
/// before them.
fn starts_entry(line: &str) -> bool {
    !(is_blank_or_comment(line) || line.starts_with(char::is_whitespace) || line.starts_with('-'))
}

fn is_blank_or_comment(line: &str) -> bool {
    let trimmed = line.trim();
    trimmed.is_empty() || trimmed.starts_with('#')
}
