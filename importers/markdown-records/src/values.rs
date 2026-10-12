//! Front-matter values as the text `itil record create --set` reads (`wiki/pages/cli/records.md`).

#[cfg(test)]
mod tests;

use serde_norway::Value;

/// The text for `--set name=<text>`: a list becomes comma separated items; `None` for a value left empty.
/// The tool reads the text by the field's kind and refuses what does not fit, so nothing is checked here.
pub fn set_text(value: &Value) -> Result<Option<String>, String> {
    match value {
        Value::Null => Ok(None),
        Value::Sequence(items) => list_text(items).map(Some),
        scalar => scalar_text(scalar).map(Some),
    }
}

/// The ids a reference value names: one id, or a list of them.
pub fn ids(value: &Value) -> Result<Vec<String>, String> {
    match value {
        Value::Null => Ok(Vec::new()),
        Value::Sequence(items) => items.iter().map(scalar_text).collect(),
        scalar => Ok(vec![scalar_text(scalar)?]),
    }
}

fn list_text(items: &[Value]) -> Result<String, String> {
    let texts: Vec<String> = items.iter().map(list_item_text).collect::<Result<_, _>>()?;
    Ok(texts.join(","))
}

/// The tool splits a list at commas, so an item holding one would silently become several.
fn list_item_text(item: &Value) -> Result<String, String> {
    let text = scalar_text(item)?;
    if text.contains(',') {
        return Err(format!("has the list item {text:?}, which holds a comma"));
    }
    Ok(text)
}

fn scalar_text(value: &Value) -> Result<String, String> {
    match value {
        Value::String(text) => Ok(text.clone()),
        Value::Number(number) => Ok(number.to_string()),
        Value::Bool(flag) => Ok(flag.to_string()),
        _ => Err("is not a text, number, true/false or a list of them".to_owned()),
    }
}
