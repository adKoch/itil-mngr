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

const NOT_PLAIN: [&str; 7] = [
    "Planned",
    "plan-start",
    "a b",
    "2fa",
    "say\"hi\"",
    "_start",
    "",
];

fn with_text_field(key: &str, name: &str) -> Trait {
    Trait::new(key, key).with_field(FieldDefinition::new(name, FieldKind::Text))
}

#[test]
fn lowercase_letters_digits_and_underscores_are_accepted() {
    let mut library = TraitLibrary::new();

    library
        .add_custom(with_text_field("cab", "cab2_decision"))
        .unwrap();
    library
        .add_base(with_text_field("plan", "planned_start"))
        .unwrap();

    assert_eq!(library.traits().len(), 2);
}

#[test]
fn a_name_that_is_not_plain_is_refused_naming_the_field_and_the_rule() {
    for name in NOT_PLAIN {
        for add in [TraitLibrary::add_custom, TraitLibrary::add_base] {
            let refusal = add(&mut TraitLibrary::new(), with_text_field("odd", name)).unwrap_err();

            assert_eq!(
                refusal,
                TraitError::FieldNameNotPlain { field: name.into() }
            );
            let message = refusal.to_string();
            assert!(
                message.contains(&format!("\"{name}\"")) && message.contains("lowercase letters")
            );
        }
    }
}

#[test]
fn a_stored_trait_reads_back_whatever_its_names() {
    let mut library = TraitLibrary::new();

    for (position, name) in NOT_PLAIN.into_iter().enumerate() {
        library
            .add_stored(with_text_field(&format!("odd{position}"), name))
            .unwrap();
    }

    assert_eq!(library.traits().len(), NOT_PLAIN.len());
}

#[test]
fn a_stored_trait_with_another_name_is_edited_but_only_gains_plain_names() {
    let mut library = TraitLibrary::new();
    library
        .add_stored(with_text_field("odd", "Planned"))
        .unwrap();
    let mut fields = library.get("odd").unwrap().fields.clone();
    fields.push(FieldDefinition::new("plan-end", FieldKind::Text));

    let refusal = library
        .edit("odd", TraitEdit::new().with_fields(fields.clone()))
        .unwrap_err();
    fields[1].name = "planned_end".into();
    library
        .edit("odd", TraitEdit::new().with_fields(fields))
        .unwrap();

    assert_eq!(
        refusal,
        TraitError::FieldNameNotPlain {
            field: "plan-end".into()
        }
    );
    assert_eq!(library.get("odd").unwrap().version, 2);
}
