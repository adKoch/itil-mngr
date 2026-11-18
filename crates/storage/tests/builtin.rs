//! The built-in values in storage: kept in indexed columns, logged, checked against the stored known names.

mod support;

use kernel::{
    BuiltinEdit, BuiltinMode, BuiltinTrait, BuiltinValue, NewRecord, RecordEdit, RecordEvent,
};
use rusqlite::Connection;
use storage::Database;
use support::*;
use tempfile::TempDir;

const DUE: &str = "2026-11-01T12:00:00Z";

fn raw_connection(folder: &TempDir) -> Connection {
    Connection::open(folder.path().join("itil.db")).unwrap()
}

fn turn(database: &mut Database, builtin: BuiltinTrait, mode: BuiltinMode) {
    database.set_builtin_mode(builtin, mode, T1).unwrap();
}

/// Adds a row to a table of managed data the way later tasks will, so the known lists hold it.
fn add_known(folder: &TempDir, table: &str, name: &str) {
    let sql = format!("INSERT INTO {table} (name, definition) VALUES (?1, '{{}}')");
    raw_connection(folder).execute(&sql, [name]).unwrap();
}

fn assign(database: &mut Database, edit: BuiltinEdit) -> Result<Vec<RecordEvent>, String> {
    let edits = vec![RecordEdit::Builtin(edit)];
    database
        .change_record("CHG-1", edits, T2)
        .map_err(|refusal| refusal.to_string())
}

#[test]
fn builtin_values_read_back_after_reopening_and_are_in_the_history() {
    let folder = TempDir::new().unwrap();
    let mut database = database_with_change_type(&folder);
    turn(&mut database, BuiltinTrait::Assignment, BuiltinMode::On);
    turn(&mut database, BuiltinTrait::Due, BuiltinMode::On);
    let draft = NewRecord::new("", 0, "Upgrade").with_builtin(BuiltinValue::Assignee, "adam");
    database.create_record("change", draft, T0).unwrap();

    let edits = vec![
        RecordEdit::Builtin(BuiltinEdit::set(BuiltinValue::Group, "dba")),
        RecordEdit::Builtin(BuiltinEdit::set(BuiltinValue::Due, DUE)),
    ];
    database.change_record("CHG-1", edits, T2).unwrap();
    drop(database);
    let reopened = open(&folder);
    let record = reopened.record("CHG-1").unwrap();

    let held: Vec<_> = record.builtin.held().map(|(_, text)| text).collect();
    assert_eq!(held, ["adam", "dba", DUE]);
    let history = reopened.events_of("CHG-1").unwrap();
    let kinds: Vec<_> = history.iter().map(RecordEvent::kind).collect();
    assert_eq!(kinds, ["created", "builtin_changed", "builtin_changed"]);
}

#[test]
fn each_builtin_value_sits_in_its_own_indexed_column() {
    let folder = TempDir::new().unwrap();
    open(&folder);
    let connection = raw_connection(&folder);

    for column in ["scope", "assignee", "assignment_group", "due"] {
        let sql = format!("EXPLAIN QUERY PLAN SELECT id FROM records WHERE {column} = 'x'");
        let plan: String = connection.query_row(&sql, [], |row| row.get(3)).unwrap();
        assert!(
            plan.contains(&format!("INDEX records_by_{column}")),
            "{plan}"
        );
    }
}

#[test]
fn a_scope_not_among_the_stored_scopes_is_refused_and_a_stored_one_kept() {
    let folder = TempDir::new().unwrap();
    let mut database = database_with_change_type(&folder);
    turn(&mut database, BuiltinTrait::Scope, BuiltinMode::On);
    add_known(&folder, "scopes", "checkout");
    create_change(&mut database, "Upgrade");

    let refusal = assign(
        &mut database,
        BuiltinEdit::set(BuiltinValue::Scope, "chekout"),
    );
    assign(
        &mut database,
        BuiltinEdit::set(BuiltinValue::Scope, "checkout"),
    )
    .unwrap();

    assert!(
        refusal
            .unwrap_err()
            .contains(r#""chekout" is not a known scope"#)
    );
    let record = database.record("CHG-1").unwrap();
    assert_eq!(record.builtin.scope.as_deref(), Some("checkout"));
}

#[test]
fn with_assignment_enforced_only_stored_users_and_groups_are_taken() {
    let folder = TempDir::new().unwrap();
    let mut database = database_with_change_type(&folder);
    turn(
        &mut database,
        BuiltinTrait::Assignment,
        BuiltinMode::Enforced,
    );
    add_known(&folder, "users", "adam");
    add_known(&folder, "groups", "dba");
    create_change(&mut database, "Upgrade");

    let unknown_user = assign(
        &mut database,
        BuiltinEdit::set(BuiltinValue::Assignee, "adma"),
    );
    let unknown_group = assign(&mut database, BuiltinEdit::set(BuiltinValue::Group, "dbx"));
    assign(
        &mut database,
        BuiltinEdit::set(BuiltinValue::Assignee, "adam"),
    )
    .unwrap();
    assign(&mut database, BuiltinEdit::set(BuiltinValue::Group, "dba")).unwrap();

    assert!(
        unknown_user
            .unwrap_err()
            .contains(r#""adma" is not a known user"#)
    );
    assert!(
        unknown_group
            .unwrap_err()
            .contains(r#""dbx" is not a known group"#)
    );
}

#[test]
fn the_tables_later_tasks_fill_exist_and_start_empty() {
    let folder = TempDir::new().unwrap();
    open(&folder);
    let connection = raw_connection(&folder);

    for table in ["scopes", "users", "groups", "views", "settings"] {
        let sql = format!("SELECT COUNT(*) FROM {table}");
        let rows: i64 = connection.query_row(&sql, [], |row| row.get(0)).unwrap();
        assert_eq!(rows, 0, "{table}");
    }
}
