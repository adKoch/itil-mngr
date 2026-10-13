use serde_json::json;

use crate::field::{FieldDefinition, FieldKind};
use crate::records::{Record, RecordEvent};
use crate::validation::FieldValues;

use super::*;

const T0: &str = "2026-10-11T09:00:00Z";
const T1: &str = "2026-10-11T10:00:00Z";

fn removal() -> TraitRemoval {
    let removed = Trait::new("vendor", "Vendor")
        .with_field(FieldDefinition::new("vendor_name", FieldKind::Text));
    let plan = RemovalPlan {
        trait_key: "vendor".into(),
        types: vec!["change".into()],
        cleared_fields: vec!["vendor_name".into()],
        rules: Vec::new(),
    };
    TraitRemoval { removed, plan }
}

fn change(id: &str) -> Record {
    Record {
        id: id.into(),
        key: "CHG-1".into(),
        type_key: "change".into(),
        number: 1,
        title: "First".into(),
        description: String::new(),
        state: "new".into(),
        created_at: T0.into(),
        updated_at: T0.into(),
        tags: Vec::new(),
        fields: FieldValues::new(),
        builtin: Default::default(),
    }
}

fn cleared(id: &str, field: &str, trait_key: &str) -> RecordEvent {
    RecordEvent::FieldCleared {
        id: id.into(),
        field: field.into(),
        from: json!("Acme"),
        trait_key: trait_key.into(),
        at: T0.into(),
    }
}

#[test]
fn each_cleared_value_comes_back_as_a_field_change() {
    let events =
        removal().restoring_events(&change("a"), &[cleared("a", "vendor_name", "vendor")], T1);

    let expected = RecordEvent::FieldChanged {
        id: "a".into(),
        field: "vendor_name".into(),
        from: None,
        to: Some(json!("Acme")),
        at: T1.into(),
    };
    assert_eq!(events, [expected]);
}

#[test]
fn values_cleared_from_other_records_fields_or_traits_do_not_come_back() {
    let others = [
        cleared("b", "vendor_name", "vendor"),
        cleared("a", "summary", "vendor"),
        cleared("a", "vendor_name", "supplier"),
    ];

    assert!(!removal().gives_values_back(&change("a"), &others));
}

#[test]
fn records_of_types_the_trait_did_not_leave_get_nothing_back() {
    let mut order = change("a");
    order.type_key = "order".into();

    let events = removal().restoring_events(&order, &[cleared("a", "vendor_name", "vendor")], T1);

    assert!(events.is_empty());
}

#[test]
fn a_stored_removal_with_an_unknown_key_is_refused() {
    let mut stored = serde_json::to_value(removal()).unwrap();
    stored["plan"]["extra"] = json!(1);

    assert!(serde_json::from_value::<TraitRemoval>(stored).is_err());
}
