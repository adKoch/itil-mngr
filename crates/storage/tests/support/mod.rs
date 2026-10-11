//! Builders shared by the integration tests: a custom trait "vendor" used by the type "change".

#![allow(dead_code)] // each test file uses part of it

use kernel::{FieldDefinition, FieldKind, NewRecord, Record, RecordType, Trait, Workflow};
use serde_json::json;
use storage::Database;
use tempfile::TempDir;

pub const T0: &str = "2026-10-11T09:00:00Z";
pub const T1: &str = "2026-10-11T10:00:00Z";
pub const T2: &str = "2026-10-11T11:00:00Z";

pub fn open(folder: &TempDir) -> Database {
    Database::open(&folder.path().join("itil.db")).unwrap()
}

pub fn vendor_trait() -> Trait {
    Trait::new("vendor", "Vendor").with_field(FieldDefinition::new("vendor_name", FieldKind::Text))
}

/// A change moves new, then assess, then closed; assessing needs the vendor's name.
pub fn change_type() -> RecordType {
    let workflow = Workflow::chain(&["new", "assess", "closed"]);
    RecordType::new("change", "Change", "CHG", workflow)
        .with_trait("vendor")
        .with_field(FieldDefinition::new("summary", FieldKind::Text))
        .requiring_on("assess", &["vendor_name"])
}

pub fn database_with_change_type(folder: &TempDir) -> Database {
    let mut database = open(folder);
    database.add_trait(vendor_trait(), T0).unwrap();
    database.add_type(change_type(), T0).unwrap();
    database
}

pub fn create_change(database: &mut Database, title: &str) -> Record {
    database
        .create_record("change", NewRecord::new("", 0, title), T0)
        .unwrap()
}

pub fn create_change_with_vendor(database: &mut Database, title: &str) -> Record {
    let draft = NewRecord::new("", 0, title).with_field("vendor_name", json!("Acme"));
    database.create_record("change", draft, T0).unwrap()
}
