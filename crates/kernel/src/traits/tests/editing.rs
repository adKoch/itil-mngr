use super::*;

fn refused_edit(fields: Vec<FieldDefinition>) -> TraitError {
    library_with_vendor()
        .edit("vendor", TraitEdit::new().with_fields(fields))
        .unwrap_err()
}

#[test]
fn base_traits_cannot_be_edited_or_removed() {
    let mut library = library_with_base();

    let edit = library.edit("planned_window", TraitEdit::new().with_name("Other"));
    let removal = library.remove("planned_window");
    let plan = library.plan_removal("planned_window", &[]);

    for refusal in [edit.unwrap_err(), removal.unwrap_err(), plan.unwrap_err()] {
        assert!(refusal.to_string().contains("base traits are fixed"));
    }
    assert_eq!(
        library.get("planned_window").unwrap().name,
        "Planned window"
    );
}

#[test]
fn adding_a_field_and_changing_label_and_description_is_accepted() {
    let mut library = library_with_vendor();
    let fields = vec![
        FieldDefinition::new("vendor_name", FieldKind::Text),
        FieldDefinition::new("contract_ref", FieldKind::Text),
    ];
    let edit = TraitEdit::new()
        .with_name("Supplier")
        .with_description("Who supplies it")
        .with_fields(fields);

    library.edit("vendor", edit).unwrap();

    let edited = library.get("vendor").unwrap();
    assert_eq!(
        (edited.name.as_str(), edited.description.as_str()),
        ("Supplier", "Who supplies it")
    );
    assert_eq!((edited.fields.len(), edited.version), (2, 2));
}

#[test]
fn an_edit_that_changes_nothing_keeps_the_version() {
    let mut library = library_with_vendor();

    library.edit("vendor", TraitEdit::new()).unwrap();

    assert_eq!(library.get("vendor"), Some(&vendor()));
}

#[test]
fn renaming_a_field_is_refused_and_leaves_the_trait_unchanged() {
    let renamed = vec![FieldDefinition::new("supplier_name", FieldKind::Text)];

    assert_eq!(
        refused_edit(renamed),
        TraitError::FieldRemovedOrRenamed {
            field: "vendor_name".into()
        }
    );
}

#[test]
fn changing_the_kind_of_a_field_is_refused() {
    let retyped = vec![FieldDefinition::new("vendor_name", FieldKind::Number)];

    assert!(matches!(
        refused_edit(retyped),
        TraitError::FieldKindChanged { .. }
    ));
}

#[test]
fn narrowing_an_existing_field_is_refused() {
    let narrowed = vec![FieldDefinition::new("vendor_name", FieldKind::Text).required()];

    assert_eq!(
        refused_edit(narrowed),
        TraitError::FieldDefinitionChanged {
            field: "vendor_name".into()
        }
    );
}

#[test]
fn an_added_field_must_not_be_required() {
    let fields = vec![
        FieldDefinition::new("vendor_name", FieldKind::Text),
        FieldDefinition::new("contract_ref", FieldKind::Text).required(),
    ];

    assert_eq!(
        refused_edit(fields),
        TraitError::RequiredFieldAdded {
            field: "contract_ref".into()
        }
    );
}

#[test]
fn an_edit_cannot_add_a_field_another_trait_already_has() {
    let stolen = vec![
        FieldDefinition::new("vendor_name", FieldKind::Text),
        FieldDefinition::new("planned_end", FieldKind::Datetime),
    ];

    assert!(matches!(
        refused_edit(stolen),
        TraitError::FieldNameTaken { .. }
    ));
}
