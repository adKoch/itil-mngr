use crate::field::{FieldDefinition, FieldKind};
use crate::fixtures::{change_type, library};
use crate::traits::{TraitError, TraitLibrary, TraitRemoval};

use super::super::*;

fn vendor() -> Trait {
    Trait::new("vendor", "Vendor").with_field(FieldDefinition::new("vendor_name", FieldKind::Text))
}

/// "vendor" was used by "change", whose authorize state needed "vendor_name", and has been removed.
fn after_vendor_removal() -> (TraitLibrary, TypeCatalog, TraitRemoval) {
    let mut library = library();
    library.add_custom(vendor().with_description("v1")).unwrap();
    let mut catalog = TypeCatalog::new();
    let change = change_type()
        .with_trait("vendor")
        .requiring_on("authorize", &["vendor_name"]);
    catalog.add(change, &library).unwrap();
    let plan = catalog.plan_removal("vendor", &library).unwrap();
    let removed = library.remove("vendor").unwrap();
    catalog.detach_trait(&removed);
    (library, catalog, TraitRemoval { removed, plan })
}

#[test]
fn restoring_puts_the_trait_and_its_rules_back_into_the_types() {
    let (mut library, mut catalog, removal) = after_vendor_removal();
    let before_removal = change_type()
        .with_trait("vendor")
        .requiring_on("authorize", &["vendor_name"]);

    let plan = catalog.restore_trait(&removal, &mut library).unwrap();

    assert_eq!(plan, removal.plan);
    assert_eq!(library.get("vendor"), Some(&removal.removed));
    assert_eq!(catalog.get("change"), Some(&before_removal));
}

#[test]
fn planning_a_restore_changes_nothing() {
    let (library, catalog, removal) = after_vendor_removal();

    let plan = catalog.plan_restore(&removal, &library).unwrap();

    assert_eq!(plan.types, ["change"]);
    assert!(library.get("vendor").is_none());
    assert!(!catalog.get("change").unwrap().uses_trait("vendor"));
}

#[test]
fn a_restore_whose_key_was_taken_since_is_refused() {
    let (mut library, mut catalog, removal) = after_vendor_removal();
    library.add_custom(Trait::new("vendor", "Other")).unwrap();

    let refusal = catalog.restore_trait(&removal, &mut library).unwrap_err();

    assert_eq!(refusal.to_string(), "trait \"vendor\" already exists");
}

#[test]
fn a_restore_whose_field_name_was_taken_since_is_refused_and_changes_nothing() {
    let (mut library, mut catalog, removal) = after_vendor_removal();
    let supplier = Trait::new("supplier", "Supplier")
        .with_field(FieldDefinition::new("vendor_name", FieldKind::Text));
    library.add_custom(supplier).unwrap();
    let untouched = (library.clone(), catalog.clone());

    let refusal = catalog.restore_trait(&removal, &mut library).unwrap_err();

    assert!(matches!(refusal, TraitError::FieldNameTaken { .. }));
    assert_eq!((library, catalog), untouched);
}

#[test]
fn a_restore_whose_field_name_a_type_took_is_refused() {
    let (mut library, mut catalog, removal) = after_vendor_removal();
    let order = RecordType::new("order", "Order", "ORD", Workflow::chain(&["new"]))
        .with_field(FieldDefinition::new("vendor_name", FieldKind::Text));
    catalog.add(order, &library).unwrap();

    let refusal = catalog.restore_trait(&removal, &mut library).unwrap_err();

    assert!(matches!(refusal, TraitError::FieldNameTakenByType { .. }));
}

#[test]
fn a_trait_stored_with_a_name_that_is_not_plain_is_restored_as_it_was() {
    let mut library = library();
    let odd =
        Trait::new("odd", "Odd").with_field(FieldDefinition::new("Odd-Name", FieldKind::Text));
    library.add_stored(odd).unwrap();
    let mut catalog = TypeCatalog::new();
    let plan = catalog.plan_removal("odd", &library).unwrap();
    let removed = library.remove("odd").unwrap();
    let removal = TraitRemoval { removed, plan };

    catalog.restore_trait(&removal, &mut library).unwrap();

    assert_eq!(library.get("odd"), Some(&removal.removed));
}
