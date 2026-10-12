use super::*;

#[test]
fn a_custom_trait_field_named_like_a_base_record_field_is_refused() {
    for name in RESERVED_FIELD_NAMES {
        let reserved =
            Trait::new("extra", "Extra").with_field(FieldDefinition::new(name, FieldKind::Text));

        let refusal = TraitLibrary::new().add_custom(reserved).unwrap_err();

        assert_eq!(
            refusal,
            TraitError::FieldNameReserved { field: name.into() }
        );
    }
}

#[test]
fn the_refusal_names_the_field_and_the_base_record() {
    let refusal = TraitError::FieldNameReserved {
        field: "state".into(),
    };

    let message = refusal.to_string();

    assert!(message.contains("\"state\"") && message.contains("base record"));
}

#[test]
fn an_edit_adding_a_reserved_field_name_is_refused() {
    let mut fields = library_with_vendor().get("vendor").unwrap().fields.clone();
    fields.push(FieldDefinition::new("title", FieldKind::Text));

    let refusal = library_with_vendor()
        .edit("vendor", TraitEdit::new().with_fields(fields))
        .unwrap_err();

    assert_eq!(
        refusal,
        TraitError::FieldNameReserved {
            field: "title".into()
        }
    );
}

#[test]
fn a_base_trait_given_to_the_library_is_checked_too() {
    let base = Trait::new("core", "Core").with_field(FieldDefinition::new("tags", FieldKind::Text));

    let refusal = TraitLibrary::new().add_base(base).unwrap_err();

    assert!(matches!(refusal, TraitError::FieldNameReserved { .. }));
}
