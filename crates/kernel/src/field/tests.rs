use super::*;

#[test]
fn a_definition_survives_a_round_trip_through_json() {
    let definition = FieldDefinition::new("impact", FieldKind::Number)
        .required()
        .with_min(1.0)
        .with_max(3.0);

    let stored = serde_json::to_string(&definition).unwrap();

    assert_eq!(
        serde_json::from_str::<FieldDefinition>(&stored).unwrap(),
        definition
    );
}

#[test]
fn a_definition_needs_only_a_name_and_a_kind() {
    let definition: FieldDefinition =
        serde_json::from_str(r#"{"name":"tags","kind":{"list":"text"}}"#).unwrap();

    assert_eq!(
        definition,
        FieldDefinition::new("tags", FieldKind::List(Box::new(FieldKind::Text)))
    );
}

#[test]
fn a_kind_is_named_in_words_for_problem_messages() {
    let kind = FieldKind::List(Box::new(FieldKind::UserReference));

    assert_eq!(kind.to_string(), "list of user reference");
}

#[test]
fn a_definition_with_an_unknown_key_is_refused() {
    let stored = r#"{"name":"tags","kind":"text","colour":"red"}"#;

    assert!(serde_json::from_str::<FieldDefinition>(stored).is_err());
}
