mod support;

use kernel::{FieldDefinition, FieldEdit, FieldKind, RecordEvent, Trait, TraitEdit};
use serde_json::json;
use storage::Database;
use support::*;
use tempfile::TempDir;

/// "vendor" removed while CHG-1 held "Acme" and CHG-2 held nothing.
fn database_after_removal(folder: &TempDir) -> Database {
    let mut database = database_with_change_type(folder);
    create_change_with_vendor(&mut database, "First");
    create_change(&mut database, "Second");
    database.remove_trait("vendor", T1).unwrap();
    database
}

fn event_count(database: &Database, key: &str) -> usize {
    database.events_of(key).unwrap().len()
}

#[test]
fn planning_a_restore_reports_its_impact_and_changes_nothing() {
    let folder = TempDir::new().unwrap();
    let database = database_after_removal(&folder);

    let impact = database.plan_trait_restore("vendor").unwrap();

    assert_eq!(impact.plan.types, ["change"]);
    assert_eq!(impact.plan.rules[0].state, "assess");
    assert_eq!(impact.records_getting_values, ["CHG-1"]);
    assert!(database.trait_library().unwrap().get("vendor").is_none());
    assert!(database.record("CHG-1").unwrap().fields.is_empty());
}

#[test]
fn restoring_brings_back_the_trait_its_types_rules_and_values() {
    let folder = TempDir::new().unwrap();
    let mut database = database_after_removal(&folder);

    database.restore_trait("vendor", T2).unwrap();

    let reopened = open(&folder);
    assert_eq!(
        reopened.trait_library().unwrap().get("vendor"),
        Some(&vendor_trait())
    );
    assert_eq!(
        reopened.type_catalog().unwrap().get("change"),
        Some(&change_type())
    );
    let record = reopened.record("CHG-1").unwrap();
    assert_eq!(record.fields["vendor_name"], json!("Acme"));
    assert!(reopened.record("CHG-2").unwrap().fields.is_empty());
}

#[test]
fn the_history_shows_the_value_coming_back() {
    let folder = TempDir::new().unwrap();
    let mut database = database_after_removal(&folder);

    database.restore_trait("vendor", T2).unwrap();

    let events = database.events_of("CHG-1").unwrap();
    let Some(RecordEvent::FieldChanged {
        field,
        from,
        to,
        at,
        ..
    }) = events.last()
    else {
        panic!("expected a field change, got {events:?}");
    };
    assert_eq!(
        (field.as_str(), from, at.as_str()),
        ("vendor_name", &None, T2)
    );
    assert_eq!(to, &Some(json!("Acme")));
    assert_eq!(event_count(&database, "CHG-2"), 1);
}

#[test]
fn a_restore_whose_field_name_was_taken_since_is_refused_and_changes_nothing() {
    let folder = TempDir::new().unwrap();
    let mut database = database_after_removal(&folder);
    let supplier = Trait::new("supplier", "Supplier")
        .with_field(FieldDefinition::new("vendor_name", FieldKind::Text));
    database.add_trait(supplier, T1).unwrap();

    let refusal = database.restore_trait("vendor", T2).unwrap_err();

    assert!(refusal.to_string().contains("vendor_name"), "{refusal}");
    assert!(database.trait_library().unwrap().get("vendor").is_none());
    assert!(database.record("CHG-1").unwrap().fields.is_empty());
    assert_eq!(event_count(&database, "CHG-1"), 2);
}

#[test]
fn a_present_trait_and_one_never_removed_are_refused_by_name() {
    let folder = TempDir::new().unwrap();
    let mut database = database_with_change_type(&folder);

    let never = database.restore_trait("ghost", T2).unwrap_err();
    let present = database.restore_trait("vendor", T2).unwrap_err();

    assert!(
        never.to_string().contains("trait \"ghost\" has no removal"),
        "{never}"
    );
    assert!(present.to_string().contains("\"vendor\""), "{present}");
}

#[test]
fn a_trait_removed_twice_comes_back_as_it_was_last_removed() {
    let folder = TempDir::new().unwrap();
    let mut database = database_after_removal(&folder);
    database.restore_trait("vendor", T2).unwrap();
    let grown = vendor_trait().with_field(FieldDefinition::new("vendor_id", FieldKind::Text));
    let edit = TraitEdit::new().with_fields(grown.fields);
    database.edit_trait("vendor", edit, T2).unwrap();
    database
        .change_field("CHG-1", FieldEdit::set("vendor_name", json!("Beta")), T2)
        .unwrap();
    database.remove_trait("vendor", T2).unwrap();

    database.restore_trait("vendor", T2).unwrap();

    assert_eq!(
        database
            .trait_library()
            .unwrap()
            .get("vendor")
            .unwrap()
            .version,
        2
    );
    assert_eq!(
        database.record("CHG-1").unwrap().fields["vendor_name"],
        json!("Beta")
    );
}
