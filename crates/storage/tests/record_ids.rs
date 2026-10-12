mod support;

use kernel::{FieldEdit, RecordEvent};
use rusqlite::Connection;
use serde_json::json;
use storage::StorageError;
use support::*;
use tempfile::TempDir;
use uuid::{Uuid, Version};

#[test]
fn a_new_record_has_a_version_7_uuid_and_its_key_and_both_read_back_after_reopening() {
    let folder = TempDir::new().unwrap();
    let mut database = database_with_change_type(&folder);
    let created = create_change(&mut database, "Upgrade");
    drop(database);

    let reopened = open(&folder).record("CHG-1").unwrap();

    assert_eq!(created.key, "CHG-1");
    let id = Uuid::parse_str(&created.id).unwrap();
    assert_eq!(id.get_version(), Some(Version::SortRand));
    assert_eq!(reopened, created);
}

#[test]
fn a_record_is_found_by_key_or_by_id() {
    let folder = TempDir::new().unwrap();
    let mut database = database_with_change_type(&folder);
    let created = create_change(&mut database, "Upgrade");

    assert_eq!(database.record(&created.key).unwrap(), created);
    assert_eq!(database.record(&created.id).unwrap(), created);
}

#[test]
fn an_unknown_key_or_id_is_refused_naming_it() {
    let folder = TempDir::new().unwrap();
    let database = database_with_change_type(&folder);
    let unknown_id = Uuid::nil().to_string();

    for name in ["CHG-9", unknown_id.as_str()] {
        let refusal = database.record(name).unwrap_err();
        assert!(matches!(&refusal, StorageError::UnknownRecord(shown) if shown == name));
        assert!(database.events_of(name).is_err());
    }
}

#[test]
fn events_refer_to_the_id_and_are_read_by_key_or_by_id() {
    let folder = TempDir::new().unwrap();
    let mut database = database_with_change_type(&folder);
    let record = create_change(&mut database, "Upgrade");
    let edit = FieldEdit::set("vendor_name", json!("Acme"));
    database.change_field(&record.key, edit, T1).unwrap();
    database.move_record(&record.id, "assess", T2).unwrap();

    let by_key = database.events_of(&record.key).unwrap();
    let by_id = database.events_of(&record.id).unwrap();

    assert_eq!(by_key, by_id);
    assert_eq!(by_key.len(), 3);
    assert!(matches!(&by_key[1], RecordEvent::FieldChanged { id, .. } if *id == record.id));
    assert_eq!(logged_record_ids(&folder), vec![record.id; 3]);
}

fn logged_record_ids(folder: &TempDir) -> Vec<String> {
    let connection = Connection::open(folder.path().join("itil.db")).unwrap();
    let mut statement = connection
        .prepare("SELECT record_id FROM events WHERE record_id IS NOT NULL ORDER BY id")
        .unwrap();
    let ids = statement.query_map([], |row| row.get(0)).unwrap();
    ids.collect::<Result<_, _>>().unwrap()
}
