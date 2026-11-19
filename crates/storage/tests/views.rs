//! Views in storage: checked against the types when added, kept after reopening, each addition and removal a schema
//! event, and their `any_of` groups answered by the database.

mod support;

use kernel::{Condition, NewRecord, Operand, Query, QueryError, Test, View, ViewError};
use rusqlite::Connection;
use serde_json::json;
use storage::{Database, ViewsError};
use support::*;
use tempfile::TempDir;

/// The kinds of the logged view events, oldest first.
fn view_events(folder: &TempDir) -> Vec<String> {
    let sql = "SELECT kind FROM events WHERE record_id IS NULL AND kind LIKE 'view_%' ORDER BY id";
    let connection = Connection::open(folder.path().join("itil.db")).unwrap();
    let mut statement = connection.prepare(sql).unwrap();
    let rows = statement.query_map([], |row| row.get(0));
    rows.unwrap().collect::<Result<_, _>>().unwrap()
}

fn vendor_is(name: &str) -> Condition {
    Condition {
        on: Operand::field("vendor_name"),
        test: Test::Eq(json!(name)),
    }
}

/// Changes from Acme or from Initech.
fn either_vendor() -> View {
    let query = Query::new().with_any(vec![vendor_is("Acme"), vendor_is("Initech")]);
    View::new("vendors", "Acme or Initech", query)
}

fn view_keys(database: &Database) -> Vec<String> {
    let views = database.views().unwrap();
    views.views().iter().map(|view| view.key.clone()).collect()
}

#[test]
fn an_added_view_reads_back_after_reopening_and_is_logged() {
    let folder = TempDir::new().unwrap();
    let mut database = database_with_change_type(&folder);

    database.add_view(either_vendor(), T1).unwrap();
    drop(database);

    let reopened = open(&folder);
    assert_eq!(
        reopened.views().unwrap().get("vendors"),
        Some(&either_vendor())
    );
    assert_eq!(view_events(&folder), ["view_added"]);
}

#[test]
fn a_view_the_types_refuse_is_not_kept() {
    let folder = TempDir::new().unwrap();
    let mut database = database_with_change_type(&folder);
    let query = Query::new().with(Operand::field("colour"), Test::Present);

    let refused = database.add_view(View::new("odd", "Odd", query), T1);

    let expected = QueryError::UnknownField("colour".into());
    assert!(
        matches!(refused, Err(ViewsError::Refused(ViewError::Query { ref error, .. })) if *error == expected),
        "{refused:?}"
    );
    assert!(view_keys(&database).is_empty());
    assert!(view_events(&folder).is_empty());
}

#[test]
fn a_removed_view_is_gone_and_logged() {
    let folder = TempDir::new().unwrap();
    let mut database = database_with_change_type(&folder);
    database.add_view(either_vendor(), T1).unwrap();

    let removed = database.remove_view("vendors", T2).unwrap();

    assert_eq!(removed, either_vendor());
    assert!(view_keys(&open(&folder)).is_empty());
    assert_eq!(view_events(&folder), ["view_added", "view_removed"]);
    let again = database.remove_view("vendors", T2);
    assert!(matches!(
        again,
        Err(ViewsError::Refused(ViewError::Unknown { .. }))
    ));
}

#[test]
fn an_any_of_group_selects_records_matching_one_of_its_conditions() {
    let folder = TempDir::new().unwrap();
    let mut database = database_with_change_type(&folder);
    let acme = create_change_with_vendor(&mut database, "From Acme").key;
    create_change(&mut database, "No vendor");
    let draft = NewRecord::new("", 0, "From Initech").with_field("vendor_name", json!("Initech"));
    let initech = database.create_record("change", draft, T0).unwrap().key;
    let query = either_vendor()
        .query
        .with(Operand::field("summary"), Test::Empty);

    let found = database.query_records(&query).unwrap();

    let keys: Vec<String> = found.into_iter().map(|record| record.key).collect();
    assert_eq!(keys, [acme, initech]);
}

#[test]
fn a_view_with_columns_reads_back_after_reopening() {
    let folder = TempDir::new().unwrap();
    let mut database = database_with_change_type(&folder);
    let showing_vendor = either_vendor().showing(vec![Operand::field("vendor_name")]);

    database.add_view(showing_vendor.clone(), T1).unwrap();
    drop(database);

    let reopened = open(&folder).views().unwrap();
    assert_eq!(reopened.get("vendors"), Some(&showing_vendor));
}

#[test]
fn a_view_whose_column_the_types_refuse_is_not_kept() {
    let folder = TempDir::new().unwrap();
    let mut database = database_with_change_type(&folder);
    let showing_colour = either_vendor().showing(vec![Operand::field("colour")]);

    let refused = database.add_view(showing_colour, T1);

    assert!(
        matches!(refused, Err(ViewsError::Refused(ViewError::Column { .. }))),
        "{refused:?}"
    );
    assert!(view_keys(&database).is_empty());
}
