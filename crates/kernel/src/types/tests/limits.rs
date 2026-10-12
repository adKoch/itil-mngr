use super::*;
use crate::traits::TraitError;

#[test]
fn an_own_number_field_with_a_nan_min_is_refused() {
    let score = FieldDefinition::new("score", FieldKind::Number).with_min(f64::NAN);
    let with_nan = simple_type("memo", "MEM").with_field(score);

    assert_eq!(
        refused(with_nan),
        TypeError::OwnField(TraitError::LimitNotFinite {
            field: "score".into(),
            check: "min"
        })
    );
}
