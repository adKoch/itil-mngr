//! Writes a JSON object as TOML text. The `toml` dependency is built for parsing only (the workspace's
//! Cargo.toml), so the export writes its own text; the tests read it back with the parser.
//!
//! The root and its items become tables (`[[traits]]`, `[[traits.fields]]`, `[types.workflow]`); anything
//! deeper is written inline, the way the pack files in `crates/cli/pack/` are.

use serde_json::{Map, Value};

/// Tables are written down to this depth: the root, its items, and their own tables.
const TABLE_DEPTH: usize = 2;

/// The keys that name an item come first, so each table reads from its key down.
const LEADING_KEYS: [&str; 2] = ["key", "name"];

pub fn document(root: &Map<String, Value>) -> String {
    let mut text = String::new();
    write_table(&mut text, &[], root);
    text
}

fn write_table(text: &mut String, path: &[&str], table: &Map<String, Value>) {
    let entries = ordered(table);
    let below_tables = path.len() >= TABLE_DEPTH;
    for (key, value) in &entries {
        if below_tables || inline_only(value) {
            text.push_str(&format!("{} = {}\n", key_text(key), line_value(value)));
        }
    }
    if below_tables {
        return;
    }
    for (key, value) in &entries {
        write_section(text, &[path, &[key.as_str()]].concat(), value);
    }
}

fn write_section(text: &mut String, path: &[&str], value: &Value) {
    let header = path
        .iter()
        .map(|key| key_text(key))
        .collect::<Vec<_>>()
        .join(".");
    match value {
        Value::Object(table) if !inline_only(value) => {
            text.push_str(&format!("\n[{header}]\n"));
            write_table(text, path, table);
        }
        Value::Array(items) if !inline_only(value) => {
            for item in items.iter().filter_map(Value::as_object) {
                text.push_str(&format!("\n[[{header}]]\n"));
                write_table(text, path, item);
            }
        }
        _ => {}
    }
}

/// Nulls are left out: TOML has none, and the kernel's types read a missing key as absent.
fn ordered(table: &Map<String, Value>) -> Vec<(&String, &Value)> {
    let mut entries: Vec<_> = table.iter().filter(|(_, value)| !value.is_null()).collect();
    entries.sort_by_key(|(key, _)| {
        let rank = LEADING_KEYS.iter().position(|leading| leading == key);
        (rank.unwrap_or(LEADING_KEYS.len()), key.as_str())
    });
    entries
}

/// Written on its key's line: anything but a non-empty table, or a non-empty list of tables.
fn inline_only(value: &Value) -> bool {
    match value {
        Value::Object(table) => table.is_empty(),
        Value::Array(items) => items.is_empty() || !items.iter().all(Value::is_object),
        _ => true,
    }
}

/// A list of tables gets one line per table; an inline table itself must stay on one line.
fn line_value(value: &Value) -> String {
    match value {
        Value::Array(items) if !items.is_empty() && items.iter().all(Value::is_object) => {
            let lines: Vec<String> = items
                .iter()
                .map(|item| format!("  {},\n", inline(item)))
                .collect();
            format!("[\n{}]", lines.concat())
        }
        other => inline(other),
    }
}

fn inline(value: &Value) -> String {
    match value {
        Value::Object(table) => inline_table(table),
        Value::Array(items) => {
            let texts: Vec<String> = items
                .iter()
                .filter(|item| !item.is_null())
                .map(inline)
                .collect();
            format!("[{}]", texts.join(", "))
        }
        Value::String(string) => quoted(string),
        // Bools and numbers are written alike in JSON and TOML; nulls never get here.
        other => other.to_string(),
    }
}

fn inline_table(table: &Map<String, Value>) -> String {
    let entries = ordered(table);
    if entries.is_empty() {
        return "{}".to_owned();
    }
    let texts: Vec<String> = entries
        .iter()
        .map(|(key, value)| format!("{} = {}", key_text(key), inline(value)))
        .collect();
    format!("{{ {} }}", texts.join(", "))
}

fn key_text(key: &str) -> String {
    let bare = !key.is_empty()
        && key.chars().all(|character| {
            character.is_ascii_alphanumeric() || character == '_' || character == '-'
        });
    if bare { key.to_owned() } else { quoted(key) }
}

/// JSON's string escapes are TOML's too; TOML also wants DEL escaped, which JSON leaves as it is.
fn quoted(string: &str) -> String {
    Value::String(string.to_owned())
        .to_string()
        .replace('\u{7f}', "\\u007F")
}

#[cfg(test)]
mod tests;
