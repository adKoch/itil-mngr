//! A database made by 0.1 (schema 4) is migrated to schema 5: the built-ins start off and its records read as before.

mod support;

use std::path::Path;

use kernel::{BuiltinModes, Record};
use rusqlite::Connection;
use rusqlite::functions::FunctionFlags;
use storage::{Database, LATEST_VERSION};
use support::*;
use tempfile::TempDir;
use uuid::Uuid;

/// The migrations 0.1 shipped: a file it wrote is at schema 4.
const ZERO_ONE_MIGRATIONS: [&str; 4] = [
    include_str!("../src/migrations/0001_initial.sql"),
    include_str!("../src/migrations/0002_text_record_ids.sql"),
    include_str!("../src/migrations/0003_opaque_record_ids.sql"),
    include_str!("../src/migrations/0004_links.sql"),
];

/// A file as 0.1 left it: one trait, one type and one record with its creation event.
fn write_zero_one_database(path: &Path) -> Record {
    let connection = Connection::open(path).unwrap();
    connection
        .create_scalar_function("new_record_id", 0, FunctionFlags::SQLITE_UTF8, |_| {
            Ok(Uuid::now_v7().to_string())
        })
        .unwrap();
    for script in ZERO_ONE_MIGRATIONS {
        connection.execute_batch(script).unwrap();
    }
    connection.pragma_update(None, "user_version", 4).unwrap();
    fill_like_zero_one(&connection)
}

fn fill_like_zero_one(connection: &Connection) -> Record {
    let insert = "INSERT INTO traits (name, definition) VALUES ('vendor', ?1)";
    connection
        .execute(insert, [serde_json::to_string(&vendor_trait()).unwrap()])
        .unwrap();
    let insert = "INSERT INTO types (name, definition) VALUES ('change', ?1)";
    connection
        .execute(insert, [serde_json::to_string(&change_type()).unwrap()])
        .unwrap();
    let record = upgrade_record();
    insert_record(connection, &record);
    insert_event(connection, &record);
    record
}

fn upgrade_record() -> Record {
    serde_json::from_value(serde_json::json!({
        "id": Uuid::now_v7().to_string(), "key": "CHG-1", "type": "change", "number": 1,
        "title": "Upgrade", "description": "", "state": "new", "created_at": T0, "updated_at": T0,
        "tags": ["db"], "fields": {"vendor_name": "Acme"}
    }))
    .unwrap()
}

fn insert_record(connection: &Connection, record: &Record) {
    connection
        .execute(
            "INSERT INTO records (id, key, type, number, title, state, created_at, updated_at, tags, fields)
             VALUES (?1, 'CHG-1', 'change', 1, 'Upgrade', 'new', ?2, ?2, '[\"db\"]', '{\"vendor_name\":\"Acme\"}')",
            [&record.id, T0],
        )
        .unwrap();
}

fn insert_event(connection: &Connection, record: &Record) {
    let payload = serde_json::to_string(&record.creation_event()).unwrap();
    connection
        .execute(
            "INSERT INTO events (record_id, kind, payload, happened_at) VALUES (?1, 'created', ?2, ?3)",
            [&record.id, &payload, T0],
        )
        .unwrap();
}

#[test]
fn a_database_of_zero_one_reaches_the_latest_schema_with_every_builtin_off() {
    let folder = TempDir::new().unwrap();
    let path = folder.path().join("itil.db");
    write_zero_one_database(&path);

    let database = Database::open(&path).unwrap();

    assert_eq!((LATEST_VERSION, database.schema_version().unwrap()), (5, 5));
    assert_eq!(database.builtin_modes().unwrap(), BuiltinModes::default());
}

#[test]
fn the_records_of_zero_one_read_as_before_and_hold_no_builtin_value() {
    let folder = TempDir::new().unwrap();
    let path = folder.path().join("itil.db");
    let written = write_zero_one_database(&path);

    let database = Database::open(&path).unwrap();
    let record = database.record("CHG-1").unwrap();

    assert_eq!(record, written);
    assert!(record.builtin.is_empty());
    assert_eq!(
        database.events_of("CHG-1").unwrap(),
        vec![written.creation_event()]
    );
}
