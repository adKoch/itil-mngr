//! TSK-003: the trait library, seen from outside the kernel crate.

mod support;

use kernel::{FieldDefinition, FieldKind, TraitEdit, TraitError, TraitLibrary, TraitOrigin};
use support::{base_library, vendor};

fn library_with_vendor() -> TraitLibrary {
    let mut library = base_library();
    library.add_custom(vendor()).unwrap();
    library
}

fn vendor_fields() -> Vec<FieldDefinition> {
    vec![FieldDefinition::new("vendor_name", FieldKind::Text)]
}

#[test]
fn test_a_custom_trait_is_listed_next_to_base_traits_with_its_origin() {
    let library = library_with_vendor();
    let origin = |key: &str| library.get(key).unwrap().origin;
    assert_eq!(origin("vendor"), TraitOrigin::Custom);
    assert_eq!(origin("planned_window"), TraitOrigin::Base);
    assert_eq!(library.traits().len(), 3);
}

#[test]
fn test_a_field_name_used_by_another_trait_is_refused_naming_both() {
    let mut library = base_library();
    let clashing = kernel::Trait::new("scheduling", "Scheduling")
        .with_field(FieldDefinition::new("planned_start", FieldKind::Datetime));
    let error = library.add_custom(clashing).unwrap_err();
    let message = error.to_string();
    assert!(message.contains("planned_start") && message.contains("planned_window"));
    assert!(library.get("scheduling").is_none());
}

#[test]
fn test_a_clash_through_an_edit_is_refused_too() {
    let mut library = library_with_vendor();
    let mut fields = vendor_fields();
    fields.push(FieldDefinition::new("assignee", FieldKind::Text));
    let error = library
        .edit("vendor", TraitEdit::new().with_fields(fields))
        .unwrap_err();
    assert!(matches!(error, TraitError::FieldNameTaken { .. }));
}

#[test]
fn test_a_base_trait_cannot_be_edited_or_removed() {
    let mut library = library_with_vendor();
    let before = library.clone();
    let edit_error = library
        .edit("planned_window", TraitEdit::new().with_name("Renamed"))
        .unwrap_err();
    let removal_error = library.remove("planned_window").unwrap_err();
    let plan_error = library.plan_removal("planned_window", &[]).unwrap_err();
    for error in [edit_error, removal_error, plan_error] {
        assert!(
            error.to_string().contains("base traits are fixed"),
            "{error}"
        );
    }
    assert_eq!(library, before);
}

#[test]
fn test_safe_edits_of_a_custom_trait_are_accepted() {
    let mut library = library_with_vendor();
    let mut fields = vendor_fields();
    fields.push(FieldDefinition::new("vendor_site", FieldKind::Text));
    let edit = TraitEdit::new()
        .with_name("Supplier")
        .with_description("Who supplies it")
        .with_fields(fields);
    library.edit("vendor", edit).unwrap();
    let edited = library.get("vendor").unwrap();
    assert_eq!(edited.name, "Supplier");
    assert_eq!(edited.description, "Who supplies it");
    assert_eq!(edited.fields.len(), 2);
}

#[test]
fn test_renaming_a_field_is_refused() {
    let mut library = library_with_vendor();
    let renamed = vec![FieldDefinition::new("supplier_name", FieldKind::Text)];
    let error = library
        .edit("vendor", TraitEdit::new().with_fields(renamed))
        .unwrap_err();
    assert!(matches!(error, TraitError::FieldRemovedOrRenamed { .. }));
}

#[test]
fn test_changing_a_field_kind_is_refused() {
    let mut library = library_with_vendor();
    let changed = vec![FieldDefinition::new("vendor_name", FieldKind::Number)];
    let error = library
        .edit("vendor", TraitEdit::new().with_fields(changed))
        .unwrap_err();
    assert!(matches!(error, TraitError::FieldKindChanged { .. }));
    assert_eq!(library.get("vendor").unwrap().fields, vendor_fields());
}

#[test]
fn test_a_removal_plan_names_the_types_and_the_fields_to_clear() {
    let library = library_with_vendor();
    let using = ["change".to_owned(), "release".to_owned()];
    let plan = library.plan_removal("vendor", &using).unwrap();
    assert_eq!(plan.types, using);
    assert_eq!(plan.cleared_fields, ["vendor_name"]);
    assert!(library.get("vendor").is_some(), "planning must not remove");
}
