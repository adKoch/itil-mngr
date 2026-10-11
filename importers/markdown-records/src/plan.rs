//! What the mapping makes of one document: the record to create and the links it starts, or why it is skipped.

#[cfg(test)]
mod tests;

use crate::document::Document;
use crate::mapping::{Mapping, TypeRule};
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
}

pub struct FieldValue {
    pub field: String,
    pub text: String,
}

/// A link of `kind` from the record to the one imported from the file whose id is `target_id`.
pub struct Reference {
    pub kind: String,
    pub target_id: String,
}

/// Every problem of the document at once, so one run shows all that needs fixing.
pub fn plan(document: &Document, mapping: &Mapping) -> Result<Plan, Vec<String>> {
    let Some(source_id) = source_id(document, mapping) else {
        return Ok(Plan::Skipped(format!(
            "no `{}` in the front matter",
            mapping.id
        )));
    };
    let Some(rule) = mapping.type_for(&source_id) else {
        return Ok(Plan::Skipped(format!(
            "no type is mapped for the id {source_id}"
        )));
    };
    let mut problems = Vec::new();
    let title = title(document, mapping, &mut problems);
    let values = field_values(document, rule, &mut problems);
    let references = references(document, mapping, &mut problems);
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
    }))
}

fn source_id(document: &Document, mapping: &Mapping) -> Option<String> {
    let value = document.value(&mapping.id)?;
    values::set_text(value).ok().flatten()
}

fn title(document: &Document, mapping: &Mapping, problems: &mut Vec<String>) -> String {
    let text = document.value(&mapping.title).map(values::set_text);
    match text {
        Some(Ok(Some(title))) => title,
        _ => {
            problems.push(format!("`{}`: a title is needed", mapping.title));
            String::new()
        }
    }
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
            Ok(ids) => found.extend(ids.into_iter().map(|target_id| Reference {
                kind: kind.clone(),
                target_id,
            })),
            Err(problem) => problems.push(format!("`{key}` {problem}")),
        }
    }
    found
}

fn description(document: &Document, mapping: &Mapping) -> String {
    if mapping.description_from_body {
        document.body.clone()
    } else {
        String::new()
    }
}
