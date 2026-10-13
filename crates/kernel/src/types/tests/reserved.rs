use super::*;
use crate::traits::TraitError;

#[test]
fn an_own_field_named_like_a_base_record_field_is_refused() {
    let with_description =
        simple_type("memo", "MEM").with_field(FieldDefinition::new("description", FieldKind::Text));

    let refusal = refused(with_description);

    assert_eq!(
        refusal,
        TypeError::OwnField(TraitError::FieldNameReserved {
            field: "description".into()
        })
    );
    assert!(refusal.to_string().contains("base record"));
}

#[test]
fn an_own_field_name_that_is_not_plain_is_refused() {
    let with_odd_name =
        simple_type("memo", "MEM").with_field(FieldDefinition::new("Memo-Text", FieldKind::Text));

    let refusal = refused(with_odd_name);

    assert_eq!(
        refusal,
        TypeError::OwnField(TraitError::FieldNameNotPlain {
            field: "Memo-Text".into()
        })
    );
}

#[test]
fn a_plain_own_field_name_is_accepted() {
    let (library, mut catalog) = catalog_with_change();
    let memo = simple_type("memo", "MEM")
        .with_field(FieldDefinition::new("cab2_decision", FieldKind::Text));

    catalog.add(memo, &library).unwrap();

    assert!(catalog.get("memo").is_some());
}

#[test]
fn a_stored_type_reads_back_with_an_own_field_name_that_is_not_plain() {
    let (library, mut catalog) = catalog_with_change();
    let memo =
        simple_type("memo", "MEM").with_field(FieldDefinition::new("Memo Text", FieldKind::Text));

    catalog.add_stored(memo, &library).unwrap();

    assert!(catalog.get("memo").is_some());
}
