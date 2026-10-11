//! Builders shared by the acceptance tests; every test file uses only a part of them.
#![allow(dead_code)]

use std::path::PathBuf;

use kernel::{
    FieldDefinition, FieldKind, FieldValues, RecordType, Trait, TraitLibrary, TraitOrigin,
    TypeCatalog, Workflow,
};
use serde_json::Value;
use storage::Database;
use tempfile::TempDir;

pub const NOW: &str = "2026-11-01T08:00:00Z";

pub fn values(pairs: &[(&str, Value)]) -> FieldValues {
    pairs
        .iter()
        .map(|(name, value)| ((*name).to_owned(), value.clone()))
        .collect()
}

pub fn planned_window() -> Trait {
    Trait::new("planned_window", "Planned window")
        .with_field(FieldDefinition::new("planned_start", FieldKind::Datetime))
        .with_field(FieldDefinition::new("planned_end", FieldKind::Datetime).after("planned_start"))
        .with_field(FieldDefinition::new("backout_plan", FieldKind::Markdown))
}

pub fn assignable() -> Trait {
    Trait::new("assignable", "Assignable")
        .with_field(FieldDefinition::new("assignee", FieldKind::UserReference))
}

pub fn vendor() -> Trait {
    Trait::new("vendor", "Vendor").with_field(FieldDefinition::new("vendor_name", FieldKind::Text))
}

pub fn base_library() -> TraitLibrary {
    let mut library = TraitLibrary::new();
    library.add_base(planned_window()).unwrap();
    library.add_base(assignable()).unwrap();
    library
}

pub fn change_type() -> RecordType {
    RecordType::new(
        "change",
        "Change",
        "CHG",
        Workflow::chain(&["new", "assess", "authorize", "scheduled"]),
    )
    .with_trait("assignable")
    .with_trait("planned_window")
    .with_field(
        FieldDefinition::new("change_type", FieldKind::Enum).with_values(&["standard", "normal"]),
    )
    .requiring_on("authorize", &["backout_plan"])
}

pub fn release_type() -> RecordType {
    RecordType::new(
        "release",
        "Release",
        "REL",
        Workflow::chain(&["new", "done"]),
    )
    .with_trait("assignable")
}

pub fn catalog_with_change() -> (TraitLibrary, TypeCatalog) {
    let library = base_library();
    let mut catalog = TypeCatalog::new();
    catalog.add(change_type(), &library).unwrap();
    (library, catalog)
}

/// A temporary folder and a database path inside a folder that does not exist yet.
pub fn temporary_database_path() -> (TempDir, PathBuf) {
    let folder = TempDir::new().unwrap();
    let path = folder.path().join("nested").join("itil.db");
    (folder, path)
}

pub struct Workspace {
    pub folder: TempDir,
    pub path: PathBuf,
    pub database: Database,
}

/// A database with the base traits, the custom trait "vendor" and the types "change" (using it) and "release" (not using it).
pub fn workspace_with_types() -> Workspace {
    let (folder, path) = temporary_database_path();
    let mut database = Database::open(&path).unwrap();
    database.add_trait(as_base(planned_window()), NOW).unwrap();
    database.add_trait(as_base(assignable()), NOW).unwrap();
    database.add_trait(vendor(), NOW).unwrap();
    database
        .add_type(change_type().with_trait("vendor"), NOW)
        .unwrap();
    database.add_type(release_type(), NOW).unwrap();
    Workspace {
        folder,
        path,
        database,
    }
}

fn as_base(new_trait: Trait) -> Trait {
    Trait {
        origin: TraitOrigin::Base,
        ..new_trait
    }
}
