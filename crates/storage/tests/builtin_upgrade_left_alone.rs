//! What turning the built-in assignment on leaves alone: a database without 0.1's base trait `assignment`, a custom
//! trait of that key, and the old trait once a restore brought it back (custom).

mod builtin_upgrade_support;

use builtin_upgrade_support::support::*;
use builtin_upgrade_support::{turn_assignment, zero_one_database};
use kernel::{BuiltinMode, FieldDefinition, FieldKind, Trait};
use serde_json::json;
use tempfile::TempDir;

#[test]
fn without_the_old_trait_only_the_mode_changes() {
    let folder = TempDir::new().unwrap();
    let mut database = database_with_change_type(&folder);
    let change = create_change_with_vendor(&mut database, "Upgrade");
    let (library, catalog) = (
        database.trait_library().unwrap(),
        database.type_catalog().unwrap(),
    );

    turn_assignment(&mut database, BuiltinMode::On).unwrap();

    assert_eq!(
        database.builtin_modes().unwrap().assignment,
        BuiltinMode::On
    );
    assert_eq!(database.record("CHG-1").unwrap(), change);
    assert_eq!(
        database.events_of("CHG-1").unwrap(),
        vec![change.creation_event()]
    );
    assert_eq!(database.trait_library().unwrap(), library);
    assert_eq!(database.type_catalog().unwrap(), catalog);
}

#[test]
fn a_custom_assignment_trait_is_left_alone() {
    let folder = TempDir::new().unwrap();
    let mut database = open(&folder);
    let custom = Trait::new("assignment", "Assignment")
        .with_field(FieldDefinition::new("assignee", FieldKind::Text));
    database.add_trait(custom, T0).unwrap();
    let library = database.trait_library().unwrap();

    turn_assignment(&mut database, BuiltinMode::On).unwrap();

    assert_eq!(database.trait_library().unwrap(), library);
}

#[test]
fn restoring_the_moved_trait_gives_its_values_back() {
    let folder = TempDir::new().unwrap();
    let mut database = zero_one_database(&folder);
    turn_assignment(&mut database, BuiltinMode::On).unwrap();

    let restored = database.restore_trait("assignment", T2).unwrap();

    assert_eq!(restored.records_getting_values, ["INC-1"]);
    let incident = database.record("INC-1").unwrap();
    assert_eq!(incident.fields.get("assignment_group"), Some(&json!("dba")));
}

#[test]
fn a_restored_trait_stays_when_assignment_is_turned_on_again() {
    let folder = TempDir::new().unwrap();
    let mut database = zero_one_database(&folder);
    turn_assignment(&mut database, BuiltinMode::On).unwrap();
    database.restore_trait("assignment", T2).unwrap();
    turn_assignment(&mut database, BuiltinMode::Off).unwrap();

    turn_assignment(&mut database, BuiltinMode::On).unwrap();

    let library = database.trait_library().unwrap();
    assert!(library.get("assignment").is_some());
    let incident = database.record("INC-1").unwrap();
    assert_eq!(incident.fields.get("assignee"), Some(&json!("adam")));
}
