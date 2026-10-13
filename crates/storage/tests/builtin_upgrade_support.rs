//! Shared by the tests of turning the built-in assignment on in a database made by 0.1: its pack gave every type
//! the base trait `assignment`.

#![allow(dead_code)] // each test file uses a part of it

#[path = "support/mod.rs"]
pub mod support;

use kernel::{
    BuiltinMode, BuiltinTrait, FieldDefinition, FieldKind, NewRecord, RecordType, Trait, Workflow,
};
use serde_json::json;
use storage::{BuiltinModeError, Database, Pack};
use support::{T0, T1, open};
use tempfile::TempDir;

/// The trait as 0.1's pack shipped it, on an incident and a task type.
fn zero_one_pack() -> Pack {
    let old = Trait::new("assignment", "Assignment")
        .with_field(FieldDefinition::new("assignee", FieldKind::UserReference))
        .with_field(FieldDefinition::new("assignment_group", FieldKind::Text));
    let typed = |key: &str, prefix: &str| {
        RecordType::new(key, key, prefix, Workflow::chain(&["new", "closed"]))
            .with_trait("assignment")
    };
    Pack {
        traits: vec![old],
        types: vec![typed("incident", "INC"), typed("task", "TSK")],
    }
}

/// INC-1 assigned to adam in dba, TSK-1 assigned to no one; every built-in off, as in 0.1.
pub fn zero_one_database(folder: &TempDir) -> Database {
    let mut database = open(folder);
    database.load_pack(&zero_one_pack(), T0).unwrap();
    let assigned = NewRecord::new("", 0, "Database down")
        .with_field("assignee", json!("adam"))
        .with_field("assignment_group", json!("dba"));
    database.create_record("incident", assigned, T0).unwrap();
    database
        .create_record("task", NewRecord::new("", 0, "Patch"), T0)
        .unwrap();
    database
}

pub fn turn_assignment(database: &mut Database, mode: BuiltinMode) -> Result<(), BuiltinModeError> {
    database
        .set_builtin_mode(BuiltinTrait::Assignment, mode, T1)
        .map(|_| ())
}
