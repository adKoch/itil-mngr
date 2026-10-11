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
