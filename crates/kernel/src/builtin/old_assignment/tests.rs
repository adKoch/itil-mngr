use serde_json::json;

use super::*;
use crate::builtin::{BuiltinMode, BuiltinModes, KnownNames};
use crate::field::{FieldDefinition, FieldKind};
use crate::types::{RecordType, Workflow};

const T1: &str = "2026-10-13T10:00:00Z";

fn old_trait(fields: &[&str]) -> Trait {
    fields
        .iter()
        .fold(Trait::new("assignment", "Assignment"), |old, name| {
            old.with_field(FieldDefinition::new(name, FieldKind::Text))
        })
}

fn library_and_catalog(old: Trait) -> (TraitLibrary, TypeCatalog) {
    let mut library = TraitLibrary::new();
    library.add_base(old).unwrap();
    let incident = RecordType::new(
        "incident",
        "Incident",
        "INC",
        Workflow::chain(&["new", "closed"]),
    )
    .with_trait("assignment");
    let mut catalog = TypeCatalog::new();
    catalog.add(incident, &library).unwrap();
    (library, catalog)
}

fn incident(number: u64, fields: serde_json::Value) -> Record {
    serde_json::from_value(json!({
        "id": format!("id-{number}"), "key": format!("INC-{number}"), "type": "incident", "number": number,
        "title": "Down", "description": "", "state": "new", "created_at": T1, "updated_at": T1,
        "tags": [], "fields": fields
    }))
    .unwrap()
}

fn assignment(mode: BuiltinMode) -> BuiltinRules {
    BuiltinRules {
        modes: BuiltinModes {
            assignment: mode,
            ..BuiltinModes::default()
        },
        known: KnownNames {
            users: vec!["adam".to_owned()],
            groups: vec!["dba".to_owned()],
            ..KnownNames::default()
        },
    }
}

#[test]
fn the_old_base_trait_is_planned_for_removal_from_its_types() {
    let (library, catalog) = library_and_catalog(old_trait(&["assignee", "assignment_group"]));

    let removal = old_assignment_removal(&library, &catalog).unwrap();

    assert_eq!(removal.removed.key, "assignment");
    assert_eq!(removal.plan.types, ["incident"]);
    assert_eq!(
        removal.plan.cleared_fields,
        ["assignee", "assignment_group"]
    );
}

#[test]
fn a_trait_keyed_assignment_with_other_fields_is_not_the_old_one() {
    let (library, catalog) = library_and_catalog(old_trait(&["assignee", "shift"]));

    assert_eq!(old_assignment_removal(&library, &catalog), None);
    assert_eq!(old_assignment_removal(&TraitLibrary::new(), &catalog), None);
}

#[test]
fn a_custom_trait_with_the_old_fields_is_not_the_old_one() {
    let (_, catalog) = library_and_catalog(old_trait(&["assignee"]));
    let mut library = TraitLibrary::new();
    library.add_custom(old_trait(&["assignee"])).unwrap();

    assert_eq!(old_assignment_removal(&library, &catalog), None);
}

#[test]
fn held_values_move_and_blank_ones_do_not() {
    let records = [
        incident(1, json!({"assignee": "adam", "assignment_group": "dba"})),
        incident(2, json!({"assignee": " "})),
    ];

    let moves = moving_events_of(&records, &assignment(BuiltinMode::On), T1).unwrap();

    let mut moved = records[0].clone();
    moves[0].iter().for_each(|event| moved.apply(event));
    assert_eq!(moved.builtin.assignee.as_deref(), Some("adam"));
    assert_eq!(moved.builtin.assignment_group.as_deref(), Some("dba"));
    assert!(moves[1].is_empty());
}

#[test]
fn enforced_refuses_unknown_names_naming_every_record_and_value() {
    let records = [
        incident(1, json!({"assignee": "bob"})),
        incident(2, json!({"assignee": "adam"})),
        incident(3, json!({"assignment_group": "ops"})),
    ];

    let refusal = moving_events_of(&records, &assignment(BuiltinMode::Enforced), T1).unwrap_err();

    assert_eq!(
        refusal.to_string(),
        "the values of the old assignment trait cannot move to the built-in values: \
         INC-1 assignee: \"bob\" is not a known user; INC-3 assignment_group: \"ops\" is not a known group"
    );
}
