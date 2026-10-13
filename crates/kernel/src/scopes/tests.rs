use super::*;

fn checkout() -> Scope {
    Scope::new("checkout", "Checkout platform")
}

#[test]
fn added_scopes_are_kept_in_order() {
    let mut scopes = Scopes::new();

    scopes.add(checkout()).unwrap();
    scopes.add(Scope::new("billing", "Billing")).unwrap();

    let keys: Vec<_> = scopes.scopes().iter().map(|scope| &scope.key).collect();
    assert_eq!(keys, ["checkout", "billing"]);
    assert_eq!(scopes.get("checkout"), Some(&checkout()));
}

#[test]
fn a_key_in_use_is_refused_naming_it() {
    let mut scopes = Scopes::new();
    scopes.add(checkout()).unwrap();

    let refusal = scopes.add(Scope::new("checkout", "Other")).unwrap_err();

    assert_eq!(refusal.to_string(), "scope \"checkout\" already exists");
    assert_eq!(scopes.scopes().len(), 1);
}

#[test]
fn a_blank_or_spaced_key_and_a_blank_name_are_refused() {
    let mut scopes = Scopes::new();

    let refusals = [
        scopes.add(Scope::new(" ", "Name")).unwrap_err(),
        scopes.add(Scope::new("check out", "Name")).unwrap_err(),
        scopes.add(Scope::new("checkout", "  ")).unwrap_err(),
    ];

    assert_eq!(
        refusals,
        [
            ScopeError::BlankKey,
            ScopeError::KeyWithSpace {
                key: "check out".to_owned()
            },
            ScopeError::BlankName {
                key: "checkout".to_owned()
            },
        ]
    );
    assert!(scopes.scopes().is_empty());
}

#[test]
fn a_scope_reads_back_what_was_written_and_refuses_unknown_keys() {
    let scope = checkout().with_description("The shop's payment flow");

    let json = serde_json::to_value(&scope).unwrap();
    let mut with_typo = json.clone();
    with_typo["nmae"] = "x".into();

    assert_eq!(serde_json::from_value::<Scope>(json).unwrap(), scope);
    assert!(serde_json::from_value::<Scope>(with_typo).is_err());
}
