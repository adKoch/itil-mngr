//! The JSON Schema (draft 2020-12) of the records of a type, built at runtime because the fields
//! are only known once the owner has defined the type (ADR-009).

use kernel::{FieldDefinition, FieldKind, RecordType};
use serde_json::{Map, Value, json};

use crate::report::Report;

#[cfg(test)]
mod tests;

const DRAFT: &str = "https://json-schema.org/draft/2020-12/schema";

pub struct TypeSchema(Value);

impl TypeSchema {
    /// `fields` are the type's trait fields then its own (`RecordType::fields`).
    pub fn new(record_type: &RecordType, fields: &[FieldDefinition]) -> Self {
        TypeSchema(json!({
            "$schema": DRAFT,
            "title": record_type.name,
            "description": "The `fields` object of a record of this type; the base record's own fields are not part of it.",
            "type": "object",
            "properties": properties(fields),
            "required": required_names(fields),
            "additionalProperties": false,
            "x-itil": itil_rules(record_type),
        }))
    }
}

/// Printed readable for people; `--json` prints the same document on one line.
impl Report for TypeSchema {
    fn human(&self) -> String {
        serde_json::to_string_pretty(&self.0).unwrap_or_else(|_| self.0.to_string())
    }

    fn json(&self) -> Value {
        self.0.clone()
    }
}

fn properties(fields: &[FieldDefinition]) -> Map<String, Value> {
    let property = |field: &FieldDefinition| (field.name.clone(), field_schema(field));
    fields.iter().map(property).collect()
}

fn required_names(fields: &[FieldDefinition]) -> Vec<&str> {
    let required = fields.iter().filter(|field| field.required);
    required.map(|field| field.name.as_str()).collect()
}

/// What JSON Schema cannot say: the workflow and the per-state rules of the type.
fn itil_rules(record_type: &RecordType) -> Value {
    json!({
        "key": record_type.key,
        "prefix": record_type.prefix,
        "workflow": record_type.workflow,
        "required_on": record_type.required_on,
    })
}

fn field_schema(field: &FieldDefinition) -> Value {
    let mut schema = value_schema(&field.kind, field);
    schema["x-itil-kind"] = json!(field.kind);
    if let Some(other_field) = &field.after {
        schema["x-itil-after"] = json!(other_field);
    }
    schema
}

fn value_schema(kind: &FieldKind, field: &FieldDefinition) -> Value {
    match kind {
        FieldKind::Text | FieldKind::UserReference | FieldKind::RecordReference => {
            json!({ "type": "string" })
        }
        FieldKind::Markdown => json!({ "type": "string", "contentMediaType": "text/markdown" }),
        FieldKind::Number => number_schema(field),
        FieldKind::Bool => json!({ "type": "boolean" }),
        FieldKind::Datetime => json!({ "type": "string", "format": "date-time" }),
        FieldKind::Enum => json!({ "type": "string", "enum": field.values }),
        FieldKind::List(item_kind) => {
            json!({ "type": "array", "items": value_schema(item_kind, field) })
        }
    }
}

fn number_schema(field: &FieldDefinition) -> Value {
    let mut schema = json!({ "type": "number" });
    if let Some(min) = field.min {
        schema["minimum"] = json!(min);
    }
    if let Some(max) = field.max {
        schema["maximum"] = json!(max);
    }
    schema
}
