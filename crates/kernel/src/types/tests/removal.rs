use crate::field::{FieldDefinition, FieldKind};
use crate::fixtures::{catalog_with_change, change_type, library};
use crate::traits::RequiredOnRule;

use super::super::*;

#[test]
fn the_plan_names_the_types_and_the_rules_that_name_the_traits_fields() {
    let (mut library, mut catalog) = catalog_with_change();
    let vendor = Trait::new("vendor", "Vendor")
        .with_field(FieldDefinition::new("vendor_name", FieldKind::Text));
    library.add_custom(vendor).unwrap();
    let with_rule = RecordType::new("order", "Order", "ORD", Workflow::chain(&["new", "done"]))
        .with_trait("vendor")
        .requiring_on("done", &["vendor_name"]);
    catalog.add(with_rule, &library).unwrap();

    let plan = catalog.plan_removal("vendor", &library).unwrap();

    assert_eq!(plan.types, ["order"]);
    assert_eq!(plan.cleared_fields, ["vendor_name"]);
    let rule = RequiredOnRule {
        type_key: "order".into(),
        state: "done".into(),
        fields: vec!["vendor_name".into()],
    };
    assert_eq!(plan.rules, [rule]);
}

#[test]
fn detaching_a_trait_takes_its_fields_out_of_the_rules_and_keeps_the_others() {
    let mut record_type = change_type().requiring_on("authorize", &["assignee"]);
    let removed = library().get("planned_window").unwrap().clone();

    record_type.detach_trait(&removed);

    assert!(!record_type.uses_trait("planned_window"));
    let expected = [("authorize".to_owned(), vec!["assignee".to_owned()])];
    assert_eq!(
        record_type.required_on.into_iter().collect::<Vec<_>>(),
        expected
    );
}

#[test]
fn a_trait_field_named_like_a_types_own_field_is_refused() {
    let (_, catalog) = catalog_with_change();
    let clashing = [FieldDefinition::new("change_type", FieldKind::Text)];

    let refusal = catalog.check_trait_fields(&clashing).unwrap_err();

    assert!(refusal.to_string().contains("own field of type \"change\""));
    assert!(catalog.check_trait_fields(&[]).is_ok());
}

#[test]
fn planning_the_removal_of_a_base_trait_is_refused() {
    let (library, catalog) = catalog_with_change();

    let refusal = catalog.plan_removal("assignable", &library);

    assert!(refusal.is_err());
}
