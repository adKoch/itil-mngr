use crate::field::{FieldDefinition, FieldKind};
use crate::fixtures::{catalog_with_change, change_type, library};

use super::*;

mod edit;
mod limits;
mod removal;
mod reserved;
mod restore;

fn refused(record_type: RecordType) -> TypeError {
    let (library, mut catalog) = catalog_with_change();
    let other = RecordType {
        key: "other".into(),
        prefix: "OTH".into(),
        ..record_type
    };
    catalog.add(other, &library).unwrap_err()
}

fn simple_type(key: &str, prefix: &str) -> RecordType {
    RecordType::new(key, key, prefix, Workflow::chain(&["new", "closed"]))
}

#[test]
fn a_type_has_the_fields_of_its_traits_plus_its_own() {
    let names: Vec<String> = change_type()
        .fields(&library())
        .unwrap()
        .into_iter()
        .map(|field| field.name)
        .collect();

    assert_eq!(
        names,
        [
            "assignee",
            "planned_start",
            "planned_end",
            "backout_plan",
            "change_type"
        ]
    );
}

#[test]
fn a_trait_missing_from_the_library_is_refused() {
    let refusal = refused(simple_type("x", "X").with_trait("ghost"));

    assert_eq!(
        refusal,
        TypeError::UnknownTrait {
            key: "ghost".into()
        }
    );
}

#[test]
fn an_own_field_whose_name_a_trait_or_another_type_holds_is_refused() {
    let text = FieldKind::Text;
    let in_trait =
        refused(simple_type("x", "X").with_field(FieldDefinition::new("assignee", text.clone())));
    let in_type =
        refused(simple_type("x", "X").with_field(FieldDefinition::new("change_type", text)));

    assert!(in_trait.to_string().contains("trait \"assignable\""));
    assert!(in_type.to_string().contains("type \"change\""));
}

#[test]
fn a_repeated_key_or_prefix_and_a_malformed_prefix_are_refused() {
    let (library, mut catalog) = catalog_with_change();

    let key = catalog
        .add(simple_type("change", "ZZ"), &library)
        .unwrap_err();
    let prefix = catalog
        .add(simple_type("other", "CHG"), &library)
        .unwrap_err();
    let malformed = catalog
        .add(simple_type("third", "chg-"), &library)
        .unwrap_err();

    assert!(matches!(key, TypeError::DuplicateKey { .. }));
    assert!(matches!(prefix, TypeError::DuplicatePrefix { .. }));
    assert!(matches!(malformed, TypeError::InvalidPrefix { .. }));
}

#[test]
fn a_workflow_or_required_on_rule_naming_something_unknown_is_refused() {
    let transition = simple_type("x", "X");
    let transition = RecordType {
        workflow: transition.workflow.with_transition("new", "nowhere"),
        ..transition
    };
    let state = refused(simple_type("x", "X").requiring_on("nowhere", &[]));
    let field = refused(simple_type("x", "X").requiring_on("new", &["ghost"]));

    assert!(matches!(
        refused(transition),
        TypeError::UnknownState { .. }
    ));
    assert!(matches!(state, TypeError::UnknownState { .. }));
    assert!(matches!(field, TypeError::UnknownRequiredField { .. }));
}

#[test]
fn a_type_survives_a_serde_round_trip() {
    let original = change_type();

    let json = serde_json::to_string(&original).unwrap();

    assert_eq!(serde_json::from_str::<RecordType>(&json).unwrap(), original);
}

#[test]
fn a_type_with_an_unknown_key_is_refused_when_read() {
    let json = r#"{"key":"x","name":"X","prefix":"X","traits":["a"],
        "workflow":{"states":["new"],"transitions":[]}}"#;

    assert!(serde_json::from_str::<RecordType>(json).is_err());
}

#[test]
fn a_type_whose_state_has_no_category_is_refused_when_added() {
    let mut record_type = simple_type("x", "X");
    record_type.workflow.categories.remove("closed");

    assert_eq!(
        refused(record_type),
        TypeError::StateWithoutCategory {
            state: "closed".into()
        }
    );
}

#[test]
fn a_transition_with_an_unknown_key_is_refused() {
    let stored = r#"{"from":"new","to":"closed","guard":"x"}"#;

    assert!(serde_json::from_str::<Transition>(stored).is_err());
}
