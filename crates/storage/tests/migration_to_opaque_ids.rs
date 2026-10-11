//! A database written at schema 2 (record id = key) is migrated to schema 3 (opaque id beside the key).

mod support;

use std::path::Path;

use kernel::{FieldEdit, RecordEvent};
use rusqlite::Connection;
use serde_json::json;
use storage::Database;
use support::*;
use tempfile::TempDir;
use uuid::Uuid;

/// A file at schema 2: built from the shipped migrations 1 and 2, then filled the way schema 2 wrote it.
fn write_schema_2_database(path: &Path) {
    let connection = Connection::open(path).unwrap();
    connection
        .execute_batch(include_str!("../src/migrations/0001_initial.sql"))
        .unwrap();
    connection
        .execute_batch(include_str!("../src/migrations/0002_text_record_ids.sql"))
        .unwrap();
    connection.pragma_update(None, "user_version", 2).unwrap();
    insert_definitions(&connection);
    insert_record_with_events(&connection);
}

fn insert_definitions(connection: &Connection) {
    let (vendor, change) = (json!(vendor_trait()), json!(change_type()));
    let insert_trait = "INSERT INTO traits (name, definition) VALUES ('vendor', ?1)";
    let insert_type = "INSERT INTO types (name, definition) VALUES ('change', ?1)";
    connection
        .execute(insert_trait, [vendor.to_string()])
        .unwrap();
    connection
        .execute(insert_type, [change.to_string()])
        .unwrap();
    insert_event(connection, "NULL", "trait_added", &vendor);
    insert_event(connection, "NULL", "type_added", &change);
}

fn insert_record_with_events(connection: &Connection) {
    insert_record(connection);
    insert_record_events(connection);
    insert_counter(connection);
}

fn insert_record(connection: &Connection) {
    connection
        .execute(
            "INSERT INTO records (id, type, number, title, state, created_at, updated_at, fields)
             VALUES ('CHG-1', 'change', 1, 'Upgrade', 'assess', ?1, ?2, '{\"vendor_name\":\"Acme\"}')",
            [T0, T2],
        )
        .unwrap();
}

fn insert_record_events(connection: &Connection) {
    let record = json!({
        "id": "CHG-1", "type": "change", "number": 1, "title": "Upgrade", "description": "",
        "state": "assess", "created_at": T0, "updated_at": T2, "tags": [],
        "fields": {"vendor_name": "Acme"}
    });
    let created = json!({"event": "created", "record": record});
    let changed = json!({"event": "field_changed", "id": "CHG-1", "field": "vendor_name",
                         "from": null, "to": "Acme", "at": T1});
    let moved = json!({"event": "moved", "id": "CHG-1", "from": "new", "to": "assess", "at": T2});
    insert_event(connection, "'CHG-1'", "created", &created);
    insert_event(connection, "'CHG-1'", "field_changed", &changed);
    insert_event(connection, "'CHG-1'", "moved", &moved);
}

fn insert_counter(connection: &Connection) {
    connection
        .execute("INSERT INTO type_counters VALUES ('change', 1)", [])
        .unwrap();
}

fn insert_event(connection: &Connection, record_id: &str, kind: &str, payload: &serde_json::Value) {
    let sql = format!(
        "INSERT INTO events (record_id, kind, payload, happened_at) VALUES ({record_id}, ?1, ?2, ?3)"
    );
    connection
        .execute(&sql, [kind, &payload.to_string(), T0])
        .unwrap();
}

#[test]
fn migrating_gives_every_record_an_id_and_keeps_its_key_and_content() {
    let folder = TempDir::new().unwrap();
    write_schema_2_database(&folder.path().join("itil.db"));

    let database = open(&folder);

    let record = database.record("CHG-1").unwrap();
    assert!(Uuid::parse_str(&record.id).is_ok());
    assert_eq!(record.key, "CHG-1");
    assert_eq!(
        (record.title.as_str(), record.state.as_str()),
        ("Upgrade", "assess")
    );
    assert_eq!(record.fields["vendor_name"], json!("Acme"));
    assert_eq!(database.record(&record.id).unwrap(), record);
}

#[test]
fn trait_and_type_events_keep_their_payload_through_the_migration() {
    let folder = TempDir::new().unwrap();
    let path = folder.path().join("itil.db");
    write_schema_2_database(&path);
    let before = payloads_without_record(&path);

    drop(open(&folder));

    assert_eq!(before.len(), 2);
    assert_eq!(payloads_without_record(&path), before);
}

fn payloads_without_record(path: &Path) -> Vec<String> {
    let connection = Connection::open(path).unwrap();
    let mut statement = connection
        .prepare("SELECT payload FROM events WHERE record_id IS NULL ORDER BY id")
        .unwrap();
    let payloads = statement.query_map([], |row| row.get(0)).unwrap();
    payloads.collect::<Result<_, _>>().unwrap()
}

#[test]
fn migrated_events_refer_to_the_new_id_and_the_record_keeps_working() {
    let folder = TempDir::new().unwrap();
    write_schema_2_database(&folder.path().join("itil.db"));
    let mut database = open(&folder);
    let record = database.record("CHG-1").unwrap();

    let events = database.events_of("CHG-1").unwrap();

    assert_eq!(events.len(), 3);
    assert!(matches!(&events[0], RecordEvent::Created { record: created } if *created == record));
    assert!(matches!(&events[1], RecordEvent::FieldChanged { id, .. } if *id == record.id));
    assert!(matches!(&events[2], RecordEvent::Moved { id, .. } if *id == record.id));
    let edit = FieldEdit::set("summary", json!("later"));
    database.change_field(&record.id, edit, T2).unwrap();
    assert_eq!(database.events_of(&record.id).unwrap().len(), 4);
    assert_eq!(create_change(&mut database, "Next").key, "CHG-2");
}

#[test]
fn opening_a_migrated_file_again_keeps_the_ids() {
    let folder = TempDir::new().unwrap();
    write_schema_2_database(&folder.path().join("itil.db"));
    let first = open(&folder).record("CHG-1").unwrap().id;

    let second = Database::open(&folder.path().join("itil.db")).unwrap();

    assert_eq!(second.record("CHG-1").unwrap().id, first);
}
