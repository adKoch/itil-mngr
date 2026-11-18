use crate::field::{FieldDefinition, FieldKind};
use crate::fixtures::{catalog_with_change, change_type};
use crate::traits::TraitLibrary;

use super::super::*;

fn cab_approval() -> Trait {
    Trait::new("cab_approval", "CAB approval")
        .with_field(FieldDefinition::new("cab_decision", FieldKind::Text).required())
}

/// The fixture library and catalog, with the custom trait "cab_approval" in the library.
fn catalog_and_cab() -> (TraitLibrary, TypeCatalog) {
    let (mut library, catalog) = catalog_with_change();
    library.add_custom(cab_approval()).unwrap();
    (library, catalog)
}

#[test]
fn an_added_trait_is_used_by_the_type_after_its_other_traits() {
    let (library, mut catalog) = catalog_and_cab();

    let edited = catalog
        .add_trait_to_type("change", "cab_approval", &library)
        .unwrap()
        .clone();

    assert_eq!(edited, change_type().with_trait("cab_approval"));
    assert_eq!(catalog.get("change"), Some(&edited));
    let names: Vec<String> = edited
        .fields(&library)
        .unwrap()
        .into_iter()
        .map(|field| field.name)
        .collect();
    assert!(names.contains(&"cab_decision".to_owned()));
}

#[test]
fn an_unknown_type_or_trait_is_refused_naming_it() {
    let (library, mut catalog) = catalog_and_cab();

    let no_type = catalog
        .add_trait_to_type("ghost", "cab_approval", &library)
        .unwrap_err();
    let no_trait = catalog
        .add_trait_to_type("change", "ghost", &library)
        .unwrap_err();

    assert_eq!(no_type.to_string(), "no type \"ghost\"");
    assert_eq!(no_trait.to_string(), "no trait \"ghost\" in the library");
}

#[test]
fn a_trait_the_type_already_uses_is_refused_and_nothing_changes() {
    let (library, mut catalog) = catalog_and_cab();
    let untouched = catalog.clone();

    let refusal = catalog
        .add_trait_to_type("change", "assignable", &library)
        .unwrap_err();

    assert_eq!(
        refusal.to_string(),
        "type \"change\" already uses trait \"assignable\""
    );
    assert_eq!(catalog, untouched);
}

#[test]
fn a_trait_with_a_field_name_the_type_has_is_refused_and_nothing_changes() {
    let (mut library, mut catalog) = catalog_with_change();
    // The library alone does not know the type's own field "change_type"; storage asks the catalog.
    let clashing = Trait::new("clashing", "Clashing")
        .with_field(FieldDefinition::new("change_type", FieldKind::Text));
    library.add_custom(clashing).unwrap();
    let untouched = catalog.clone();

    let refusal = catalog
        .add_trait_to_type("change", "clashing", &library)
        .unwrap_err();

    assert_eq!(
        refusal,
        TypeError::FieldNameTaken {
            field: "change_type".into(),
            owner: "type \"change\"".into()
        }
    );
    assert_eq!(catalog, untouched);
}
