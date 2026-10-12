//! What the mapping makes of one document: the record to create and the links it starts, or why it is skipped.

#[cfg(test)]
mod tests;

use crate::document::Document;
use crate::mapping::{Mapping, TitleFallback, TypeRule};
use crate::values;

pub enum Plan {
    Record(PlannedRecord),
    /// Not a record the mapping knows; the reason is reported, and is not a problem.
    Skipped(String),
}

pub struct PlannedRecord {
    /// The file's own id, which other files refer to and which marks the record as imported.
    pub source_id: String,
    pub type_key: String,
    pub title: String,
    pub description: String,
    pub values: Vec<FieldValue>,
    pub references: Vec<Reference>,
    /// Set only when the type's rule translates statuses and the file has one.
    pub status: Option<Status>,
}

/// The file's status and the state the mapping translates it to; `None` when it names none for this value.
pub struct Status {
    pub value: String,
    pub state: Option<String>,
}

pub struct FieldValue {
    pub field: String,
    pub text: String,
}

/// A link of `kind` from the record to the one imported from the file whose id is `target_id`.
#[derive(PartialEq)]
pub struct Reference {
    pub kind: String,
    pub target_id: String,
}

/// Every problem of the document at once, so one run shows all that needs fixing.
pub fn plan(document: &Document, mapping: &Mapping) -> Result<Plan, Vec<String>> {
    let (source_id, rule) = match mapped_source(document, mapping) {
        Ok(mapped) => mapped,
        Err(reason) => return Ok(Plan::Skipped(reason)),
    };
    let mut problems = Vec::new();
    let title = title(document, mapping, &source_id);
    let title = keep_problem(title, &mut problems).unwrap_or_default();
    let values = field_values(document, rule, &mut problems);
    let references = references(document, mapping, &mut problems);
    let status = keep_problem(status(document, mapping, rule), &mut problems).flatten();
    if !problems.is_empty() {
        return Err(problems);
    }
    Ok(Plan::Record(PlannedRecord {
        source_id,
        type_key: rule.type_key.clone(),
        title,
        description: description(document, mapping),
        values,
        references,
        status,
    }))
}

/// The file's id and the rule for it, or why the file is no record the mapping knows.
fn mapped_source<'a>(
    document: &Document,
    mapping: &'a Mapping,
) -> Result<(String, &'a TypeRule), String> {
    let Some(source_id) = source_id(document, mapping) else {
        return Err(format!("no `{}` in the front matter", mapping.id));
    };
    match mapping.type_for(&source_id) {
        Some(rule) => Ok((source_id, rule)),
        None => Err(format!("no type is mapped for the id {source_id}")),
    }
}

fn source_id(document: &Document, mapping: &Mapping) -> Option<String> {
    let value = document.value(&mapping.id)?;
    values::set_text(value).ok().flatten()
}

/// The value, or `None` with its problem added to the file's list.
fn keep_problem<T>(result: Result<T, String>, problems: &mut Vec<String>) -> Option<T> {
    result.map_err(|problem| problems.push(problem)).ok()
}

/// A title left out or empty (`title:`) takes the mapping's fallback; `title: ""` goes to the tool, which refuses it.
fn title(document: &Document, mapping: &Mapping, source_id: &str) -> Result<String, String> {
    let written = document.value(&mapping.title).map(values::set_text);
    let fallback = || match mapping.title_fallback? {
        TitleFallback::Heading => document.first_heading(),
        TitleFallback::Id => Some(source_id.to_owned()),
    };
    let title = match written {
        Some(Ok(Some(title))) => Some(title),
        None | Some(Ok(None)) => fallback(),
        Some(Err(_)) => None,
    };
    title.ok_or_else(|| format!("`{}`: a title is needed", mapping.title))
}

fn field_values(
    document: &Document,
    rule: &TypeRule,
    problems: &mut Vec<String>,
) -> Vec<FieldValue> {
    let mut found = Vec::new();
    for (key, field) in &rule.fields {
        let Some(value) = document.value(key) else {
            continue;
        };
        match values::set_text(value) {
            Ok(Some(text)) => found.push(FieldValue {
                field: field.clone(),
                text,
            }),
            Ok(None) => {}
            Err(problem) => problems.push(format!("`{key}` {problem}")),
        }
    }
    found
}

fn references(
    document: &Document,
    mapping: &Mapping,
    problems: &mut Vec<String>,
) -> Vec<Reference> {
    let mut found = Vec::new();
    for (key, kind) in &mapping.links {
        let Some(value) = document.value(key) else {
            continue;
        };
        match values::ids(value) {
            Ok(ids) => add_new_references(&mut found, kind, ids),
            Err(problem) => problems.push(format!("`{key}` {problem}")),
        }
    }
    found
}

/// A link named twice is planned once: the tool refuses a second link of the same kind to the same record.
fn add_new_references(found: &mut Vec<Reference>, kind: &str, ids: Vec<String>) {
    for target_id in ids {
        let reference = Reference {
            kind: kind.to_owned(),
            target_id,
        };
        if !found.contains(&reference) {
            found.push(reference);
        }
    }
}

/// The status is carried over only for a type whose rule translates statuses; a file without one keeps the first
/// state.
fn status(
    document: &Document,
    mapping: &Mapping,
    rule: &TypeRule,
) -> Result<Option<Status>, String> {
    if rule.states.is_empty() {
        return Ok(None);
    }
    let Some(value) = document.value(&mapping.status) else {
        return Ok(None);
    };
    let text =
        values::set_text(value).map_err(|problem| format!("`{}` {problem}", mapping.status))?;
    Ok(text.map(|value| Status {
        state: rule.states.get(&value).cloned(),
        value,
    }))
}

fn description(document: &Document, mapping: &Mapping) -> String {
    if mapping.description_from_body {
        document.body.clone()
    } else {
        String::new()
    }
}
