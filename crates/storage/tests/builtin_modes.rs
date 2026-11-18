//! The built-in traits' modes in storage: kept after reopening, each change a schema event in the log.

mod support;

use kernel::{BuiltinMode, BuiltinTrait};
use rusqlite::Connection;
use storage::BuiltinModeError;
use support::*;
use tempfile::TempDir;

/// The payloads of the logged mode changes, oldest first.
fn mode_changes_logged(folder: &TempDir) -> Vec<String> {
    let connection = Connection::open(folder.path().join("itil.db")).unwrap();
    let sql = "SELECT payload FROM events WHERE record_id IS NULL AND kind = 'builtin_mode_changed' ORDER BY id";
    let mut statement = connection.prepare(sql).unwrap();
    let rows = statement.query_map([], |row| row.get(0));
    rows.unwrap().collect::<Result<_, _>>().unwrap()
}

#[test]
fn modes_read_back_after_reopening_and_each_change_is_a_schema_event() {
    let folder = TempDir::new().unwrap();
    let mut database = open(&folder);

    database
        .set_builtin_mode(BuiltinTrait::Assignment, BuiltinMode::On, T1)
        .unwrap();
    database
        .set_builtin_mode(BuiltinTrait::Due, BuiltinMode::Enforced, T2)
        .unwrap();
    drop(database);
    let modes = open(&folder).builtin_modes().unwrap();

    assert_eq!(
        (modes.scope, modes.assignment, modes.due),
        (BuiltinMode::Off, BuiltinMode::On, BuiltinMode::Enforced)
    );
    let logged = mode_changes_logged(&folder);
    assert_eq!(logged.len(), 2);
    assert!(logged[1].contains(r#""builtin":"due","from":"off","to":"enforced""#));
}

#[test]
fn giving_a_builtin_its_mode_again_logs_nothing() {
    let folder = TempDir::new().unwrap();
    let mut database = open(&folder);

    let change = database
        .set_builtin_mode(BuiltinTrait::Due, BuiltinMode::Off, T1)
        .unwrap();

    assert_eq!(change, None);
    assert!(mode_changes_logged(&folder).is_empty());
}

#[test]
fn a_mode_the_kernel_refuses_is_neither_kept_nor_logged() {
    let folder = TempDir::new().unwrap();
    let mut database = open(&folder);

    let refusal = database
        .set_builtin_mode(BuiltinTrait::Scope, BuiltinMode::Enforced, T1)
        .unwrap_err();

    assert!(matches!(refusal, BuiltinModeError::Refused(_)));
    assert_eq!(database.builtin_modes().unwrap().scope, BuiltinMode::Off);
    assert!(mode_changes_logged(&folder).is_empty());
}
