use super::*;

fn trait_with_limits(min: Option<f64>, max: Option<f64>) -> Trait {
    let mut score = FieldDefinition::new("score", FieldKind::Number);
    score.min = min;
    score.max = max;
    Trait::new("scored", "Scored").with_field(score)
}

fn not_finite(check: &'static str) -> TraitError {
    TraitError::LimitNotFinite {
        field: "score".into(),
        check,
    }
}

#[test]
fn a_nan_min_is_refused_naming_the_field_and_the_check() {
    let refusal = TraitLibrary::new()
        .add_custom(trait_with_limits(Some(f64::NAN), None))
        .unwrap_err();

    assert_eq!(refusal, not_finite("min"));
    assert!(refusal.to_string().contains("\"score\"") && refusal.to_string().contains("min"));
}

#[test]
fn an_infinite_max_is_refused() {
    let refusal = TraitLibrary::new()
        .add_custom(trait_with_limits(None, Some(f64::INFINITY)))
        .unwrap_err();

    assert_eq!(refusal, not_finite("max"));
}

#[test]
fn an_edit_adding_a_field_with_a_non_finite_limit_is_refused() {
    let mut fields = library_with_vendor().get("vendor").unwrap().fields.clone();
    fields.push(FieldDefinition::new("score", FieldKind::Number).with_min(f64::NEG_INFINITY));

    let refusal = library_with_vendor()
        .edit("vendor", TraitEdit::new().with_fields(fields))
        .unwrap_err();

    assert_eq!(refusal, not_finite("min"));
}

#[test]
fn finite_limits_are_accepted() {
    let finite = trait_with_limits(Some(1.0), Some(3.0));

    assert!(TraitLibrary::new().add_custom(finite).is_ok());
}
