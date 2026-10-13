mod support;

use kernel::{FieldDefinition, FieldKind, RecordType, Trait, TraitOrigin, Workflow};
use storage::{Database, ImportError, Imported, Pack, PackKeys};
use support::*;
use tempfile::TempDir;

/// A base trait "vendor", a custom trait "cost" and the type "change" using "vendor".
fn exported_pack() -> Pack {
    let mut base_vendor = vendor_trait();
    base_vendor.origin = TraitOrigin::Base;
    let cost =
        Trait::new("cost", "Cost").with_field(FieldDefinition::new("amount", FieldKind::Number));
    Pack {
        traits: vec![base_vendor, cost],
        types: vec![change_type()],
    }
}

fn keys(traits: &[&str], types: &[&str]) -> PackKeys {
    let owned = |keys: &[&str]| keys.iter().map(|key| key.to_string()).collect();
    PackKeys {
        traits: owned(traits),
        types: owned(types),
        views: Vec::new(),
    }
}

fn event_count(folder: &TempDir) -> usize {
    let connection = rusqlite::Connection::open(folder.path().join("itil.db")).unwrap();
    connection
        .query_row("SELECT count(*) FROM events", [], |row| row.get(0))
        .unwrap()
}

fn conflicts_of(database: &mut Database, pack: &Pack) -> Vec<String> {
    match database.import_pack(pack, T1).unwrap_err() {
        ImportError::Conflicts(conflicts) => conflicts.iter().map(ToString::to_string).collect(),
        other => panic!("expected conflicts, got {other}"),
    }
}

#[test]
fn an_import_into_an_empty_database_adds_every_trait_with_its_origin_and_every_type() {
    let folder = TempDir::new().unwrap();
    let mut database = open(&folder);

    let imported = database.import_pack(&exported_pack(), T0).unwrap();

    assert_eq!(imported.added, keys(&["vendor", "cost"], &["change"]));
    let library = open(&folder).trait_library().unwrap();
    assert_eq!(library.traits(), exported_pack().traits.as_slice());
    assert_eq!(
        open(&folder).type_catalog().unwrap().types(),
        &[change_type()]
    );
    assert_eq!(event_count(&folder), 3);
}

#[test]
fn importing_what_is_already_there_reports_it_unchanged_and_writes_nothing() {
    let folder = TempDir::new().unwrap();
    let mut database = open(&folder);
    database.import_pack(&exported_pack(), T0).unwrap();

    let imported = database.import_pack(&exported_pack(), T1).unwrap();

    let expected = Imported {
        added: PackKeys::default(),
        unchanged: keys(&["vendor", "cost"], &["change"]),
    };
    assert_eq!(imported, expected);
    assert_eq!(event_count(&folder), 3);
}

#[test]
fn a_conflicting_import_names_each_conflict_and_keeps_nothing() {
    let folder = TempDir::new().unwrap();
    let mut database = database_with_change_type(&folder);
    let mut pack = exported_pack();
    pack.traits[1]
        .fields
        .push(FieldDefinition::new("summary", FieldKind::Text));
    let other_change = RecordType::new("change", "Change", "CHG", Workflow::chain(&["new"]));
    pack.types = vec![other_change];

    let conflicts = conflicts_of(&mut database, &pack);

    assert_eq!(conflicts.len(), 3, "{conflicts:?}");
    assert!(conflicts[0].starts_with("trait \"vendor\": the key is in use"));
    assert!(conflicts[1].starts_with("trait \"cost\"") && conflicts[1].contains("summary"));
    assert!(conflicts[2].starts_with("type \"change\": the key is in use"));
    assert!(database.trait_library().unwrap().get("cost").is_none());
    assert_eq!(event_count(&folder), 2);
}

#[test]
fn one_conflict_keeps_the_rest_of_the_file_out_too() {
    let folder = TempDir::new().unwrap();
    let mut database = open(&folder);
    let mut pack = exported_pack();
    pack.types.push(RecordType::new(
        "broken",
        "Broken",
        "BRK",
        Workflow::chain(&[]),
    ));

    let conflicts = conflicts_of(&mut database, &pack);

    assert_eq!(conflicts.len(), 1, "{conflicts:?}");
    assert!(conflicts[0].starts_with("type \"broken\""));
    assert!(database.trait_library().unwrap().traits().is_empty());
    assert!(database.type_catalog().unwrap().types().is_empty());
    assert_eq!(event_count(&folder), 0);
}

#[test]
fn a_file_holding_a_key_twice_is_refused() {
    let folder = TempDir::new().unwrap();
    let mut database = open(&folder);
    let mut pack = exported_pack();
    pack.traits.push(pack.traits[1].clone());

    let conflicts = conflicts_of(&mut database, &pack);

    assert_eq!(conflicts, ["trait \"cost\": the file holds it twice"]);
}

#[test]
fn a_key_twice_in_the_file_is_refused_even_when_identical_to_the_stored_trait() {
    let folder = TempDir::new().unwrap();
    let mut database = open(&folder);
    database.import_pack(&exported_pack(), T0).unwrap();
    let mut pack = exported_pack();
    pack.traits.push(pack.traits[1].clone());
    let task = RecordType::new("task", "Task", "TSK", Workflow::chain(&["open"]));
    pack.types.push(task);

    let conflicts = conflicts_of(&mut database, &pack);

    assert_eq!(conflicts, ["trait \"cost\": the file holds it twice"]);
    assert!(database.type_catalog().unwrap().get("task").is_none());
    assert_eq!(event_count(&folder), 3);
}
