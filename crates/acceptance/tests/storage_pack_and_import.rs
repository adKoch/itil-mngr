//! TSK-019 (load a pack, base traits fixed, created file), TSK-021 and TSK-026 (import all or nothing, key twice),
//! TSK-022 and TSK-026 (event order of a removal) through the storage crate.

mod support;

use kernel::{
    FieldDefinition, FieldKind, NewRecord, RecordType, Trait, TraitEdit, TraitOrigin, Workflow,
};
use rusqlite::Connection;
use serde_json::json;
use storage::{Database, ImportError, Pack};
use support::{NOW, assignable, change_type, planned_window, temporary_database_path, vendor};

fn pack() -> Pack {
    Pack {
        traits: vec![planned_window(), assignable()],
        types: vec![change_type()],
    }
}

fn schema_events(path: &std::path::Path) -> Vec<String> {
    let connection = Connection::open(path).unwrap();
    let mut statement = connection
        .prepare("SELECT kind FROM events WHERE record_id IS NULL ORDER BY rowid")
        .unwrap();
    statement
        .query_map([], |row| row.get(0))
        .unwrap()
        .map(Result::unwrap)
        .collect()
}

#[test]
fn a_loaded_pack_stays_base_and_is_logged_after_reopening() {
    let (_folder, path) = temporary_database_path();
    let mut database = Database::open(&path).unwrap();
    assert!(database.created_file());
    database.load_pack(&pack(), NOW).unwrap();
    drop(database);
    let reopened = Database::open(&path).unwrap();
    assert!(!reopened.created_file());
    let library = reopened.trait_library().unwrap();
    for key in ["planned_window", "assignable"] {
        assert_eq!(library.get(key).unwrap().origin, TraitOrigin::Base);
    }
    assert!(reopened.type_catalog().unwrap().get("change").is_some());
    let kinds = schema_events(&path);
    assert_eq!(
        kinds.iter().filter(|kind| *kind == "trait_added").count(),
        2
    );
    assert_eq!(kinds.iter().filter(|kind| *kind == "type_added").count(), 1);
}

#[test]
fn a_refused_pack_adds_nothing_of_the_set() {
    let (_folder, path) = temporary_database_path();
    let mut database = Database::open(&path).unwrap();
    let broken =
        RecordType::new("broken", "Broken", "BRK", Workflow::chain(&["new"])).with_trait("missing");
    let mut invalid = pack();
    invalid.types.push(broken);
    let refused = database.load_pack(&invalid, NOW).unwrap_err();
    assert!(refused.to_string().contains("broken"), "{refused}");
    assert!(database.trait_library().unwrap().traits().is_empty());
    assert!(database.type_catalog().unwrap().types().is_empty());
    database.add_trait(vendor(), NOW).unwrap();
    let mut clash = pack();
    clash.traits.push(vendor());
    let refused = database.load_pack(&clash, NOW).unwrap_err();
    assert!(refused.to_string().contains("vendor"), "{refused}");
    assert_eq!(database.trait_library().unwrap().traits().len(), 1);
}

#[test]
fn a_base_trait_cannot_be_edited_or_removed() {
    let (_folder, path) = temporary_database_path();
    let mut database = Database::open(&path).unwrap();
    database.load_pack(&pack(), NOW).unwrap();
    let edit = TraitEdit::new().with_name("Renamed");
    let edited = database
        .edit_trait("planned_window", edit, NOW)
        .unwrap_err();
    assert!(
        edited.to_string().contains("planned_window") && edited.to_string().contains("base"),
        "{edited}"
    );
    let removed = database.remove_trait("planned_window", NOW).unwrap_err();
    assert!(
        removed.to_string().contains("planned_window") && removed.to_string().contains("base"),
        "{removed}"
    );
    assert!(
        database
            .trait_library()
            .unwrap()
            .get("planned_window")
            .is_some()
    );
}

#[test]
fn an_import_with_a_conflict_or_a_key_twice_writes_nothing() {
    let (_folder, path) = temporary_database_path();
    let mut database = Database::open(&path).unwrap();
    database.add_trait(vendor(), NOW).unwrap();
    let events_before = schema_events(&path);
    let different =
        Trait::new("vendor", "Vendor").with_field(FieldDefinition::new("other", FieldKind::Text));
    let conflict = Pack {
        traits: vec![assignable(), different],
        types: vec![],
    };
    let Err(ImportError::Conflicts(list)) = database.import_pack(&conflict, NOW) else {
        panic!("a conflicting import is refused");
    };
    assert!(list.iter().any(|item| item.key == "vendor"));
    let twice = Pack {
        traits: vec![vendor(), vendor()],
        types: vec![],
    };
    let Err(ImportError::Conflicts(list)) = database.import_pack(&twice, NOW) else {
        panic!("a key named twice is refused");
    };
    assert!(list.iter().any(|item| item.key == "vendor"), "{list:?}");
    assert_eq!(database.trait_library().unwrap().traits().len(), 1);
    assert_eq!(schema_events(&path), events_before);
}

#[test]
fn a_removal_logs_nothing_between_the_cleared_values_and_the_removal_entry() {
    let mut workspace = support::workspace_with_types();
    for title in ["a", "b"] {
        let new = NewRecord::new("ignored", 0, title)
            .with_field("change_type", json!("normal"))
            .with_field("vendor_name", json!("Acme"));
        workspace
            .database
            .create_record("change", new, NOW)
            .unwrap();
    }
    workspace.database.remove_trait("vendor", NOW).unwrap();
    let connection = Connection::open(&workspace.path).unwrap();
    let mut statement = connection
        .prepare("SELECT kind FROM events ORDER BY rowid")
        .unwrap();
    let kinds: Vec<String> = statement
        .query_map([], |row| row.get(0))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    let removal = kinds
        .iter()
        .rposition(|kind| kind.contains("trait_removed"))
        .expect("a removal entry");
    assert!(
        kinds[removal - 2..removal]
            .iter()
            .all(|kind| kind == "field_cleared"),
        "{kinds:?}"
    );
    assert_eq!(removal, kinds.len() - 1, "{kinds:?}");
}
