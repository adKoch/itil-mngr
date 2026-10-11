use super::*;

fn count_rows(connection: &Connection, table: &str) -> i64 {
    connection
        .query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |row| {
            row.get(0)
        })
        .unwrap()
}

#[test]
fn a_new_database_is_brought_to_the_latest_version() {
    let mut connection = Connection::open_in_memory().unwrap();
    migrate(&mut connection).unwrap();
    assert_eq!(schema_version(&connection).unwrap(), LATEST_VERSION);
}

#[test]
fn migrating_twice_changes_nothing() {
    let mut connection = Connection::open_in_memory().unwrap();
    migrate(&mut connection).unwrap();
    migrate(&mut connection).unwrap();
    assert_eq!(schema_version(&connection).unwrap(), LATEST_VERSION);
}

#[test]
fn only_the_missing_migrations_are_applied_in_order_and_once() {
    let mut connection = Connection::open_in_memory().unwrap();
    let first = "CREATE TABLE one (n INTEGER); INSERT INTO one VALUES (1);";
    let second = "CREATE TABLE two (n INTEGER); INSERT INTO two SELECT n + 1 FROM one;";
    migrate_with(&mut connection, &[first]).unwrap();
    migrate_with(&mut connection, &[first, second]).unwrap();
    migrate_with(&mut connection, &[first, second]).unwrap();
    assert_eq!(schema_version(&connection).unwrap(), 2);
    assert_eq!(count_rows(&connection, "one"), 1);
    assert_eq!(count_rows(&connection, "two"), 1);
}

#[test]
fn a_failing_migration_leaves_the_version_untouched() {
    let mut connection = Connection::open_in_memory().unwrap();
    let result = migrate_with(&mut connection, &["CREATE TABLE a (n); NOT SQL;"]);
    assert!(result.is_err());
    assert_eq!(schema_version(&connection).unwrap(), 0);
}

#[test]
fn a_database_from_a_newer_tool_is_refused() {
    let mut connection = Connection::open_in_memory().unwrap();
    connection
        .pragma_update(None, "user_version", LATEST_VERSION + 1)
        .unwrap();
    let result = migrate(&mut connection);
    assert!(matches!(result, Err(StorageError::SchemaTooNew { .. })));
}
