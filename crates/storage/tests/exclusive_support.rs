//! Builders for the exclusive-window tests (TSK-050): reservations of a resource under the trait "booking".
//! Included by `exclusive_windows*.rs` with `#[path]`; as a test target of its own it holds no tests.

#![allow(dead_code)] // each test file uses part of it

use std::path::{Path, PathBuf};

use kernel::{
    ExclusiveWindow, FieldDefinition, FieldKind, NewRecord, Record, RecordType, StateCategory,
    Trait, Workflow,
};
use serde_json::{Value, json};
use storage::{Database, HeldWindow, StorageError};
use tempfile::TempDir;

pub const AT: &str = "2026-11-18T09:00:00Z";

/// A time on 2026-11-18 (`HH:MM`, UTC) as a datetime field holds it.
pub fn time(clock: &str) -> String {
    format!("2026-11-18T{clock}:00Z")
}

pub fn booking_trait() -> Trait {
    Trait::new("booking", "Booking")
        .with_field(FieldDefinition::new("resource", FieldKind::Text))
        .with_field(FieldDefinition::new("start", FieldKind::Datetime))
        .with_field(FieldDefinition::new("end", FieldKind::Datetime))
}

pub fn exclusive_booking_trait() -> Trait {
    booking_trait().with_exclusive(ExclusiveWindow::new(&["resource"], "start", "end"))
}

/// New and active are open; a cancelled reservation can be reopened.
pub fn reservation_type() -> RecordType {
    let workflow = Workflow::chain(&["new", "active", "cancelled"])
        .with_transition("new", "cancelled")
        .with_transition("cancelled", "active")
        .with_category("new", StateCategory::New)
        .with_category("active", StateCategory::Active)
        .with_category("cancelled", StateCategory::Cancelled);
    RecordType::new("reservation", "Reservation", "RSV", workflow).with_trait("booking")
}

pub fn database_path(folder: &TempDir) -> PathBuf {
    folder.path().join("itil.db")
}

/// A database whose reservations follow the given booking trait.
pub fn database_with(folder: &TempDir, booking: Trait) -> Database {
    let mut database = Database::open(&database_path(folder)).unwrap();
    database.add_trait(booking, AT).unwrap();
    database.add_type(reservation_type(), AT).unwrap();
    database
}

pub fn database_with_exclusive_rule(folder: &TempDir) -> Database {
    database_with(folder, exclusive_booking_trait())
}

pub fn reserve(
    database: &mut Database,
    resource: &str,
    (start, end): (&str, &str),
) -> Result<Record, StorageError> {
    let draft = NewRecord::new("", 0, "Reserve")
        .with_field("resource", json!(resource))
        .with_field("start", json!(time(start)))
        .with_field("end", json!(time(end)));
    database.create_record("reservation", draft, AT)
}

/// The windows a refusal names as (key, start, end); panics on any other result.
pub fn held_windows<T: std::fmt::Debug>(
    result: Result<T, StorageError>,
) -> Vec<(String, String, String)> {
    match result {
        Err(StorageError::WindowConflict { held }) => held.into_iter().map(described).collect(),
        other => panic!("expected a window conflict, got {other:?}"),
    }
}

fn described(window: HeldWindow) -> (String, String, String) {
    (window.key, window.start, window.end)
}

pub fn window(key: &str, (start, end): (&str, &str)) -> (String, String, String) {
    (key.to_owned(), time(start), time(end))
}

/// Rows in a table, read through a connection of its own.
pub fn count_rows(path: &Path, table: &str) -> i64 {
    let connection = rusqlite::Connection::open(path).unwrap();
    let sql = format!("SELECT count(*) FROM {table}");
    connection.query_row(&sql, [], |row| row.get(0)).unwrap()
}

pub fn field(record: &Record, name: &str) -> Value {
    record.fields[name].clone()
}
