use super::*;

const T1: &str = "2026-10-13T10:00:00Z";

#[test]
fn every_builtin_starts_off() {
    let modes = BuiltinModes::default();

    for builtin in BuiltinTrait::ALL {
        assert_eq!(modes.mode_of(builtin), BuiltinMode::Off);
    }
}

#[test]
fn a_mode_change_is_an_event_that_replays_onto_the_modes() {
    let mut modes = BuiltinModes::default();

    let change = modes
        .change_of(BuiltinTrait::Assignment, BuiltinMode::Enforced, T1)
        .unwrap()
        .unwrap();
    modes.apply(&change);

    assert_eq!(change.from, BuiltinMode::Off);
    assert_eq!(modes.assignment, BuiltinMode::Enforced);
    assert_eq!(
        (modes.scope, modes.due),
        (BuiltinMode::Off, BuiltinMode::Off)
    );
}

#[test]
fn giving_the_mode_a_builtin_has_is_no_change() {
    let modes = BuiltinModes::default();

    let change = modes.change_of(BuiltinTrait::Due, BuiltinMode::Off, T1);

    assert_eq!(change, Ok(None));
}

#[test]
fn scope_cannot_be_enforced_before_the_server() {
    let modes = BuiltinModes::default();

    let refusal = modes
        .change_of(BuiltinTrait::Scope, BuiltinMode::Enforced, T1)
        .unwrap_err();

    assert_eq!(
        refusal.to_string(),
        "the built-in trait scope cannot be enforced yet"
    );
}

#[test]
fn a_mode_change_reads_back_what_was_written_and_refuses_unknown_keys() {
    let change = BuiltinModes::default()
        .change_of(BuiltinTrait::Scope, BuiltinMode::On, T1)
        .unwrap()
        .unwrap();

    let json = serde_json::to_value(&change).unwrap();
    let mut with_typo = json.clone();
    with_typo["bultin"] = "scope".into();

    assert_eq!(json["builtin"], "scope");
    assert_eq!(
        serde_json::from_value::<BuiltinModeChanged>(json).unwrap(),
        change
    );
    assert!(serde_json::from_value::<BuiltinModeChanged>(with_typo).is_err());
}

#[test]
fn modes_and_values_refuse_unknown_keys() {
    let modes = r#"{"scope":"on","assignment":"off","due":"off","priority":"on"}"#;
    let values = r#"{"assigne":"adam"}"#;

    assert!(serde_json::from_str::<BuiltinModes>(modes).is_err());
    assert!(serde_json::from_str::<BuiltinValues>(values).is_err());
}

#[test]
fn names_find_the_traits_modes_and_values() {
    assert_eq!(
        BuiltinTrait::named("assignment"),
        Some(BuiltinTrait::Assignment)
    );
    assert_eq!(BuiltinMode::named("enforced"), Some(BuiltinMode::Enforced));
    assert_eq!(
        BuiltinValue::named("assignment_group"),
        Some(BuiltinValue::Group)
    );
    assert_eq!(BuiltinValue::named("priority"), None);
}

#[test]
fn a_value_serialises_under_its_name() {
    for value in BuiltinValue::ALL {
        assert_eq!(serde_json::to_value(value).unwrap(), value.name());
    }
}
