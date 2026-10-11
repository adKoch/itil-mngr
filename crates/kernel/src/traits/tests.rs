use crate::field::{FieldDefinition, FieldKind};

use super::*;

fn planned_window() -> Trait {
    Trait::new("planned_window", "Planned window")
        .with_field(FieldDefinition::new("planned_start", FieldKind::Datetime))
        .with_field(FieldDefinition::new("planned_end", FieldKind::Datetime).after("planned_start"))
}

fn vendor() -> Trait {
    Trait::new("vendor", "Vendor").with_field(FieldDefinition::new("vendor_name", FieldKind::Text))
}

fn library_with_base() -> TraitLibrary {
    let mut library = TraitLibrary::new();
    library.add_base(planned_window()).unwrap();
    library
}

fn library_with_vendor() -> TraitLibrary {
    let mut library = library_with_base();
    library.add_custom(vendor()).unwrap();
    library
}

fn keys(types: &[&str]) -> Vec<String> {
    types.iter().map(|key| (*key).to_owned()).collect()
}

#[test]
fn a_custom_trait_is_added_and_listed_next_to_the_base_trait() {
    let library = library_with_vendor();

    let origins: Vec<_> = library
        .traits()
        .iter()
        .map(|t| (t.key.as_str(), t.origin))
        .collect();

    assert_eq!(
        origins,
        [
            ("planned_window", TraitOrigin::Base),
            ("vendor", TraitOrigin::Custom)
        ]
    );
}

#[test]
fn a_field_name_already_in_the_library_is_refused_naming_field_and_owner() {
    let mut library = library_with_base();
    let clash = Trait::new("schedule", "Schedule")
        .with_field(FieldDefinition::new("planned_start", FieldKind::Datetime));

    let refusal = library.add_custom(clash).unwrap_err();

    assert_eq!(
        refusal,
        TraitError::FieldNameTaken {
            field: "planned_start".into(),
            owner: "planned_window".into()
        }
    );
    assert!(refusal.to_string().contains("planned_start"));
    assert!(refusal.to_string().contains("planned_window"));
}

#[test]
fn a_repeated_field_name_inside_one_trait_is_refused() {
    let repeated = vendor().with_field(FieldDefinition::new("vendor_name", FieldKind::Text));

    assert!(TraitLibrary::new().add_custom(repeated).is_err());
}

#[test]
fn an_enum_field_without_values_is_refused() {
    let broken =
        Trait::new("risk", "Risk").with_field(FieldDefinition::new("level", FieldKind::Enum));

    assert_eq!(
        TraitLibrary::new().add_custom(broken),
        Err(TraitError::EnumWithoutValues {
            field: "level".into()
        })
    );
}

#[test]
fn a_trait_key_is_used_once() {
    let mut library = library_with_vendor();

    assert!(matches!(
        library.add_custom(vendor()),
        Err(TraitError::DuplicateKey { .. })
    ));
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
fn renaming_a_field_is_refused_and_leaves_the_trait_unchanged() {
    let mut library = library_with_vendor();
    let renamed = vec![FieldDefinition::new("supplier_name", FieldKind::Text)];

    let refusal = library
        .edit("vendor", TraitEdit::new().with_fields(renamed))
        .unwrap_err();

    assert_eq!(
        refusal,
        TraitError::FieldRemovedOrRenamed {
            field: "vendor_name".into()
        }
    );
    assert_eq!(library.get("vendor"), Some(&vendor()));
}

#[test]
fn changing_the_kind_of_a_field_is_refused() {
    let mut library = library_with_vendor();
    let retyped = vec![FieldDefinition::new("vendor_name", FieldKind::Number)];

    let refusal = library
        .edit("vendor", TraitEdit::new().with_fields(retyped))
        .unwrap_err();

    assert!(matches!(refusal, TraitError::FieldKindChanged { .. }));
}

#[test]
fn an_edit_cannot_add_a_field_another_trait_already_has() {
    let mut library = library_with_vendor();
    let stolen = vec![
        FieldDefinition::new("vendor_name", FieldKind::Text),
        FieldDefinition::new("planned_end", FieldKind::Datetime),
    ];

    let refusal = library
        .edit("vendor", TraitEdit::new().with_fields(stolen))
        .unwrap_err();

    assert!(matches!(refusal, TraitError::FieldNameTaken { .. }));
}

#[test]
fn a_removal_plan_names_the_types_and_the_fields_to_clear() {
    let library = library_with_vendor();

    let plan = library
        .plan_removal("vendor", &keys(&["change", "release"]))
        .unwrap();

    assert_eq!(plan.types, keys(&["change", "release"]));
    assert_eq!(plan.cleared_fields, keys(&["vendor_name"]));
    assert!(library.get("vendor").is_some(), "planning must not remove");
}

#[test]
fn removing_a_custom_trait_frees_its_field_names() {
    let mut library = library_with_vendor();

    library.remove("vendor").unwrap();

    assert!(library.add_custom(vendor()).is_ok());
}

#[test]
fn a_trait_survives_a_round_trip_through_json() {
    let stored = serde_json::to_string(library_with_vendor().traits()).unwrap();

    let restored: Vec<Trait> = serde_json::from_str(&stored).unwrap();

    assert_eq!(restored, library_with_vendor().traits());
}
