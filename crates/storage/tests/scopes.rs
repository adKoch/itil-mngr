//! Scopes in storage: kept after reopening, each added one a schema event, the known scopes of record changes.

mod support;

use kernel::{BuiltinEdit, BuiltinMode, BuiltinTrait, BuiltinValue, RecordEdit, Scope, ScopeError};
use rusqlite::Connection;
use storage::{Database, ScopesError};
use support::*;
use tempfile::TempDir;

fn raw_connection(folder: &TempDir) -> Connection {
    Connection::open(folder.path().join("itil.db")).unwrap()
}

/// The payloads of the logged scope additions, oldest first.
fn scopes_logged(folder: &TempDir) -> Vec<String> {
    let sql =
        "SELECT payload FROM events WHERE record_id IS NULL AND kind = 'scope_added' ORDER BY id";
    let connection = raw_connection(folder);
    let mut statement = connection.prepare(sql).unwrap();
    let rows = statement.query_map([], |row| row.get(0));
    rows.unwrap().collect::<Result<_, _>>().unwrap()
}

fn checkout() -> Scope {
    Scope::new("checkout", "Checkout platform")
}

fn scope_keys(database: &Database) -> Vec<String> {
    let scopes = database.scopes().unwrap();
    scopes
        .scopes()
        .iter()
        .map(|scope| scope.key.clone())
        .collect()
}

fn give_scope(database: &mut Database, scope: &str) -> Result<(), String> {
    let edits = vec![RecordEdit::Builtin(BuiltinEdit::set(
        BuiltinValue::Scope,
        scope,
    ))];
    let changed = database.change_record("CHG-1", edits, T2);
    changed.map(drop).map_err(|refusal| refusal.to_string())
}

#[test]
fn added_scopes_read_back_after_reopening_and_each_is_a_schema_event() {
    let folder = TempDir::new().unwrap();
    let mut database = open(&folder);

    database.add_scope(checkout(), T1).unwrap();
    database
        .add_scope(Scope::new("billing", "Billing"), T2)
        .unwrap();
    drop(database);
    let reopened = open(&folder);

    assert_eq!(scope_keys(&reopened), ["checkout", "billing"]);
    assert_eq!(
        reopened.scopes().unwrap().get("checkout"),
        Some(&checkout())
    );
    let logged = scopes_logged(&folder);
    assert_eq!(logged.len(), 2);
    assert!(logged[0].contains(r#""key":"checkout","name":"Checkout platform""#));
}

#[test]
fn a_key_in_use_is_refused_and_nothing_is_kept_or_logged() {
    let folder = TempDir::new().unwrap();
    let mut database = open(&folder);
    database.add_scope(checkout(), T1).unwrap();

    let refusal = database.add_scope(Scope::new("checkout", "Other"), T2);

    assert!(matches!(
        refusal,
        Err(ScopesError::Refused(ScopeError::KeyInUse { .. }))
    ));
    assert_eq!(
        refusal.unwrap_err().to_string(),
        "scope \"checkout\" already exists"
    );
    assert_eq!(
        database.scopes().unwrap().get("checkout"),
        Some(&checkout())
    );
    assert_eq!(scopes_logged(&folder).len(), 1);
}

#[test]
fn with_scope_on_a_record_takes_only_an_added_scope() {
    let folder = TempDir::new().unwrap();
    let mut database = database_with_change_type(&folder);
    create_change(&mut database, "Upgrade");
    database
        .set_builtin_mode(BuiltinTrait::Scope, BuiltinMode::On, T1)
        .unwrap();
    database.add_scope(checkout(), T1).unwrap();

    let refusal = give_scope(&mut database, "chekout").unwrap_err();
    give_scope(&mut database, "checkout").unwrap();

    assert!(
        refusal.contains(r#""chekout" is not a known scope"#),
        "{refusal}"
    );
    let record = database.record("CHG-1").unwrap();
    assert_eq!(record.builtin.scope.as_deref(), Some("checkout"));
}

#[test]
fn a_stored_scope_with_an_unknown_key_is_refused_when_read() {
    let folder = TempDir::new().unwrap();
    let database = open(&folder);
    let definition = r#"{"key":"checkout","name":"Checkout","owner":"adam"}"#;
    raw_connection(&folder)
        .execute(
            "INSERT INTO scopes (name, definition) VALUES ('checkout', ?1)",
            [definition],
        )
        .unwrap();

    let refusal = database.scopes().unwrap_err();

    assert!(matches!(refusal, ScopesError::Storage(_)), "{refusal}");
}
