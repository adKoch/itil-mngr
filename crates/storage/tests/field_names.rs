//! TSK-046: field names are plain when written; a database written before that rule still opens.

mod support;

use kernel::{FieldDefinition, FieldKind, TraitEdit, TraitError};
use serde_json::json;
use storage::{Database, StorageError};
use support::*;
use tempfile::TempDir;

/// The change type with CHG-1, whose stored trait field "vendor_name" was renamed "Vendor-Name" in the file,
/// as a database written before the rule could hold it.
fn database_with_a_stored_odd_name(folder: &TempDir) -> Database {
    let mut database = database_with_change_type(folder);
    create_change_with_vendor(&mut database, "Upgrade");
    let connection = rusqlite::Connection::open(folder.path().join("itil.db")).unwrap();
    let stored = [
        ("traits", "definition"),
        ("types", "definition"),
        ("records", "fields"),
    ];
    for (table, column) in stored {
        let sql = format!(
            "UPDATE {table} SET {column} = replace({column}, 'vendor_name', 'Vendor-Name')"
        );
        connection.execute(&sql, []).unwrap();
    }
    open(folder)
}

#[test]
fn a_database_with_a_stored_name_that_is_not_plain_opens_and_its_records_read() {
    let folder = TempDir::new().unwrap();
    let database = database_with_a_stored_odd_name(&folder);

    let record = database.record("CHG-1").unwrap();

    assert_eq!(record.fields.get("Vendor-Name"), Some(&json!("Acme")));
    assert!(database.type_catalog().unwrap().get("change").is_some());
}

#[test]
fn a_stored_trait_is_still_edited_but_a_new_field_needs_a_plain_name() {
    let folder = TempDir::new().unwrap();
    let mut database = database_with_a_stored_odd_name(&folder);
    let mut fields = database
        .trait_library()
        .unwrap()
        .get("vendor")
        .unwrap()
        .fields
        .clone();
    fields.push(FieldDefinition::new("Vendor-Site", FieldKind::Text));

    let refusal = database.edit_trait("vendor", TraitEdit::new().with_fields(fields.clone()), T1);
    fields[1].name = "vendor_site".into();
    database
        .edit_trait("vendor", TraitEdit::new().with_fields(fields), T1)
        .unwrap();

    assert!(matches!(
        refusal,
        Err(StorageError::Trait(TraitError::FieldNameNotPlain { field })) if field == "Vendor-Site"
    ));
}

#[test]
fn a_new_trait_with_a_name_that_is_not_plain_is_refused_and_not_stored() {
    let folder = TempDir::new().unwrap();
    let mut database = open(&folder);
    let odd =
        kernel::Trait::new("odd", "Odd").with_field(FieldDefinition::new("Odd", FieldKind::Text));

    let refusal = database.add_trait(odd, T0);

    assert!(matches!(
        refusal,
        Err(StorageError::Trait(TraitError::FieldNameNotPlain { .. }))
    ));
    assert!(database.trait_library().unwrap().get("odd").is_none());
}
