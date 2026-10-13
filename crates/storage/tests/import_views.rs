//! TSK-045: views in an import, checked against the types the file brings and kept all or nothing with them.

mod support;

use kernel::{Operand, Query, Test, View};
use rusqlite::Connection;
use serde_json::json;
use storage::{Database, ImportError, Pack};
use support::*;
use tempfile::TempDir;

fn pack() -> Pack {
    Pack {
        traits: vec![vendor_trait()],
        types: vec![change_type()],
    }
}

/// Changes from Acme: a view on a field of the file's own trait.
fn acme() -> View {
    let query = Query::new().with(Operand::field("vendor_name"), Test::Eq(json!("Acme")));
    View::new("acme", "Acme changes", query)
}

fn colour_view() -> View {
    let query = Query::new().with(Operand::field("colour"), Test::Eq(json!("red")));
    View::new("red", "Red", query)
}

fn schema_events(folder: &TempDir) -> Vec<String> {
    let sql = "SELECT kind FROM events WHERE record_id IS NULL ORDER BY id";
    let connection = Connection::open(folder.path().join("itil.db")).unwrap();
    let mut statement = connection.prepare(sql).unwrap();
    let rows = statement.query_map([], |row| row.get(0));
    rows.unwrap().collect::<Result<_, _>>().unwrap()
}

fn conflicts_of(database: &mut Database, views: &[View]) -> Vec<String> {
    match database.import_pack_with_views(&pack(), views, T1) {
        Err(ImportError::Conflicts(conflicts)) => {
            conflicts.iter().map(ToString::to_string).collect()
        }
        other => panic!("expected conflicts, got {other:?}"),
    }
}

#[test]
fn an_import_adds_views_over_the_types_it_brings_each_with_its_event() {
    let folder = TempDir::new().unwrap();
    let mut database = open(&folder);

    let imported = database
        .import_pack_with_views(&pack(), &[acme()], T0)
        .unwrap();

    assert_eq!(imported.added.views, ["acme"]);
    assert_eq!(open(&folder).views().unwrap().views(), &[acme()]);
    let events = ["trait_added", "type_added", "view_added"];
    assert_eq!(schema_events(&folder), events);
}

#[test]
fn an_identical_view_is_unchanged_and_writes_nothing() {
    let folder = TempDir::new().unwrap();
    let mut database = open(&folder);
    database
        .import_pack_with_views(&pack(), &[acme()], T0)
        .unwrap();

    let imported = database
        .import_pack_with_views(&pack(), &[acme()], T1)
        .unwrap();

    assert_eq!(imported.unchanged.views, ["acme"]);
    assert!(imported.added.views.is_empty());
    assert_eq!(schema_events(&folder).len(), 3);
}

#[test]
fn a_view_key_in_use_with_other_content_refuses_the_file() {
    let folder = TempDir::new().unwrap();
    let mut database = database_with_change_type(&folder);
    database.add_view(acme(), T0).unwrap();
    let mut renamed = acme();
    renamed.name = "Other".to_owned();

    let conflicts = conflicts_of(&mut database, &[renamed]);

    assert_eq!(
        conflicts,
        ["view \"acme\": the key is in use with a different content"]
    );
    assert_eq!(database.views().unwrap().views(), &[acme()]);
}

#[test]
fn a_view_on_a_field_the_database_lacks_refuses_the_whole_file() {
    let folder = TempDir::new().unwrap();
    let mut database = open(&folder);

    let conflicts = conflicts_of(&mut database, &[acme(), colour_view()]);

    assert_eq!(conflicts.len(), 1, "{conflicts:?}");
    assert!(conflicts[0].starts_with("view \"red\": "), "{conflicts:?}");
    assert!(conflicts[0].contains("colour"), "{conflicts:?}");
    assert!(database.trait_library().unwrap().traits().is_empty());
    assert!(database.views().unwrap().views().is_empty());
    assert!(schema_events(&folder).is_empty());
}

#[test]
fn a_view_named_twice_in_the_file_is_refused() {
    let folder = TempDir::new().unwrap();
    let mut database = open(&folder);

    let conflicts = conflicts_of(&mut database, &[acme(), acme()]);

    assert_eq!(conflicts, ["view \"acme\": the file holds it twice"]);
}

#[test]
fn a_view_with_a_bad_key_or_no_name_is_refused_naming_the_key_once() {
    let folder = TempDir::new().unwrap();
    let mut database = open(&folder);
    let spaced = View::new("two words", "Two words", Query::new());
    let unnamed = View::new("unnamed", " ", Query::new());

    let conflicts = conflicts_of(&mut database, &[spaced, unnamed]);

    assert_eq!(
        conflicts,
        [
            "view \"two words\": the key cannot hold spaces",
            "view \"unnamed\": it needs a name",
        ]
    );
}
