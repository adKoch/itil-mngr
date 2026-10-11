use kernel::{FieldDefinition, FieldKind, RecordType, Workflow};
use serde_json::json;

use super::TypeSchema;
use crate::report::Report;

fn schema_of(fields: Vec<FieldDefinition>) -> serde_json::Value {
    let workflow = Workflow::chain(&["new", "closed"]);
    let record_type =
        RecordType::new("change", "Change", "CHG", workflow).requiring_on("closed", &["score"]);
    TypeSchema::new(&record_type, &fields).json()
}

#[test]
fn a_number_field_carries_its_range_and_is_required_when_declared() {
    let score = FieldDefinition::new("score", FieldKind::Number)
        .required()
        .with_min(1.0)
        .with_max(5.0);

    let schema = schema_of(vec![score]);

    assert_eq!(schema["properties"]["score"]["minimum"], json!(1.0));
    assert_eq!(schema["properties"]["score"]["maximum"], json!(5.0));
    assert_eq!(schema["required"], json!(["score"]));
}

#[test]
fn an_enum_field_lists_its_values() {
    let risk = FieldDefinition::new("risk", FieldKind::Enum).with_values(&["low", "high"]);

    let schema = schema_of(vec![risk]);

    assert_eq!(schema["properties"]["risk"]["enum"], json!(["low", "high"]));
    assert_eq!(schema["properties"]["risk"]["x-itil-kind"], json!("enum"));
}

#[test]
fn a_list_field_describes_its_items() {
    let kind = FieldKind::List(Box::new(FieldKind::Enum));
    let labels = FieldDefinition::new("labels", kind).with_values(&["a"]);

    let schema = schema_of(vec![labels]);

    let property = &schema["properties"]["labels"];
    assert_eq!(property["type"], json!("array"));
    assert_eq!(property["items"]["enum"], json!(["a"]));
}

#[test]
fn the_workflow_and_required_on_rules_are_included() {
    let schema = schema_of(vec![FieldDefinition::new("score", FieldKind::Number)]);

    assert_eq!(
        schema["x-itil"]["workflow"]["states"],
        json!(["new", "closed"])
    );
    assert_eq!(schema["x-itil"]["required_on"]["closed"], json!(["score"]));
    assert_eq!(schema["$schema"], json!(super::DRAFT));
}
