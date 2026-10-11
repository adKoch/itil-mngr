use crate::field::{FieldDefinition, FieldKind};

use super::*;

mod editing;
mod limits;
mod reserved;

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
        .map(|listed| (listed.key.as_str(), listed.origin))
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

    assert_eq!(
        TraitLibrary::new().add_custom(repeated),
        Err(TraitError::FieldRepeated {
            field: "vendor_name".into()
        })
    );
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
