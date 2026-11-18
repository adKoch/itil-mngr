use crate::traits::{TraitEdit, TraitError};

use super::*;

fn refusal_of(rule: ExclusiveWindow) -> TraitError {
    let mut library = TraitLibrary::new();
    let unworkable = Trait {
        exclusive: Some(rule),
        ..booking()
    };
    library.add_custom(unworkable).unwrap_err()
}

#[test]
fn a_trait_with_a_rule_is_added_and_gives_the_rule_back() {
    let mut library = TraitLibrary::new();
    library.add_custom(booking()).unwrap();

    let stored = serde_json::to_string(library.get("booking").unwrap()).unwrap();
    let read_back: Trait = serde_json::from_str(&stored).unwrap();

    assert_eq!(read_back.exclusive, Some(booking_rule()));
    assert!(stored.contains(r#""exclusive":{"on":["resource"],"start":"start","end":"end"}"#));
}

#[test]
fn a_rule_naming_a_field_the_trait_lacks_is_refused_naming_it() {
    let refusal = refusal_of(ExclusiveWindow::new(&["service"], "start", "end"));

    assert_eq!(
        refusal,
        TraitError::ExclusiveFieldUnknown {
            field: "service".into()
        }
    );
    assert!(refusal.to_string().contains("exclusive window"));
}

#[test]
fn a_window_field_that_is_not_a_datetime_is_refused_naming_it() {
    let refusal = refusal_of(ExclusiveWindow::new(&["resource"], "resource", "end"));

    assert_eq!(
        refusal,
        TraitError::ExclusiveWindowNotDatetime {
            field: "resource".into(),
            kind: FieldKind::Text
        }
    );
    assert!(refusal.to_string().contains("\"resource\""));
}

#[test]
fn a_window_end_the_trait_lacks_is_refused_naming_it() {
    let refusal = refusal_of(ExclusiveWindow::new(&["resource"], "start", "until"));

    assert_eq!(
        refusal,
        TraitError::ExclusiveFieldUnknown {
            field: "until".into()
        }
    );
}

#[test]
fn a_rule_without_a_key_or_with_one_window_field_is_refused() {
    let keyless = refusal_of(ExclusiveWindow::new(&[], "start", "end"));
    let empty = refusal_of(ExclusiveWindow::new(&["resource"], "start", "start"));

    assert_eq!(keyless, TraitError::ExclusiveWithoutKey);
    assert_eq!(
        empty,
        TraitError::ExclusiveWindowEmpty {
            field: "start".into()
        }
    );
}

#[test]
fn a_trait_stored_before_the_rule_existed_reads_back_unchanged() {
    let stored = r#"{"key":"vendor","name":"Vendor","description":"","version":2,"origin":"custom","fields":[{"name":"vendor_name","kind":"text"}]}"#;
    let read: Trait = serde_json::from_str(stored).unwrap();
    let mut library = TraitLibrary::new();
    library.add_stored(read.clone()).unwrap();

    assert_eq!(read.exclusive, None);
    assert_eq!(serde_json::to_string(&read).unwrap(), stored);
}

#[test]
fn an_edit_of_the_trait_keeps_its_rule() {
    let mut library = TraitLibrary::new();
    library.add_custom(booking()).unwrap();
    let mut fields = booking().fields;
    fields.push(FieldDefinition::new("purpose", FieldKind::Text));

    library
        .edit("booking", TraitEdit::new().with_fields(fields))
        .unwrap();

    assert_eq!(
        library.get("booking").unwrap().exclusive,
        Some(booking_rule())
    );
}

#[test]
fn an_unknown_key_in_a_rule_is_refused_when_read() {
    let typo = r#"{"on":["resource"],"start":"start","end":"end","overlap":"warn"}"#;

    assert!(serde_json::from_str::<ExclusiveWindow>(typo).is_err());
}
