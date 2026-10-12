mod support;

use kernel::{LinkEvent, RelationError, RelationKind};
use storage::{Database, StorageError};
use support::*;
use tempfile::TempDir;

fn two_changes(folder: &TempDir) -> Database {
    let mut database = database_with_change_type(folder);
    create_change(&mut database, "first");
    create_change(&mut database, "second");
    database
}

#[test]
fn a_link_is_listed_from_both_ends_by_key() {
    let folder = TempDir::new().unwrap();
    let mut database = two_changes(&folder);
    database
        .add_link("CHG-1", "depends_on", "CHG-2", T1)
        .unwrap();

    let source = database.links_of("CHG-1").unwrap();
    let target = database.links_of("CHG-2").unwrap();

    assert_eq!(source.outgoing[0].key, "CHG-2");
    assert_eq!(source.outgoing[0].kind, RelationKind::DependsOn);
    assert!(source.incoming.is_empty());
    assert_eq!(target.incoming[0].key, "CHG-1");
    assert!(target.outgoing.is_empty());
}

#[test]
fn links_and_their_events_survive_reopening_and_refer_to_ids() {
    let folder = TempDir::new().unwrap();
    let mut database = two_changes(&folder);
    database
        .add_link("CHG-1", "depends_on", "CHG-2", T1)
        .unwrap();
    database
        .add_link("CHG-1", "relates_to", "CHG-2", T1)
        .unwrap();
    database
        .remove_link("CHG-1", "relates_to", "CHG-2", T2)
        .unwrap();
    let ids = (
        database.record("CHG-1").unwrap().id,
        database.record("CHG-2").unwrap().id,
    );
    drop(database);

    let database = open(&folder);

    let links = database.links_of("CHG-1").unwrap();
    assert_eq!(links.outgoing.len(), 1);
    assert_eq!(links.outgoing[0].id, ids.1);
    let kinds: Vec<&str> = database
        .link_events_of("CHG-1")
        .unwrap()
        .iter()
        .map(LinkEvent::kind)
        .collect();
    assert_eq!(kinds, ["link_added", "link_added", "link_removed"]);
    let LinkEvent::LinkAdded { id, target, .. } = &database.link_events_of(&ids.0).unwrap()[0]
    else {
        panic!("expected an added link");
    };
    assert_eq!((id, target), (&ids.0, &ids.1));
}

#[test]
fn link_events_do_not_appear_among_the_record_events() {
    let folder = TempDir::new().unwrap();
    let mut database = two_changes(&folder);
    database
        .add_link("CHG-1", "depends_on", "CHG-2", T1)
        .unwrap();

    assert_eq!(database.events_of("CHG-1").unwrap().len(), 1);
    assert_eq!(database.events_of("CHG-2").unwrap().len(), 1);
    assert!(database.link_events_of("CHG-2").unwrap().is_empty());
}

#[test]
fn refused_links_leave_nothing_behind() {
    let folder = TempDir::new().unwrap();
    let mut database = two_changes(&folder);
    database
        .add_link("CHG-1", "depends_on", "CHG-2", T1)
        .unwrap();

    let refused = [
        database.add_link("CHG-1", "blames", "CHG-2", T2),
        database.add_link("CHG-1", "depends_on", "CHG-9", T2),
        database.add_link("CHG-1", "depends_on", "CHG-1", T2),
        database.add_link("CHG-1", "depends_on", "CHG-2", T2),
        database.remove_link("CHG-2", "depends_on", "CHG-1", T2),
    ];

    assert!(matches!(
        refused[0],
        Err(StorageError::Relation(RelationError::UnknownKind(_)))
    ));
    assert!(matches!(refused[1], Err(StorageError::UnknownRecord(_))));
    assert!(refused[2..].iter().all(Result::is_err));
    assert_eq!(database.link_events_of("CHG-1").unwrap().len(), 1);
    assert_eq!(database.links_of("CHG-1").unwrap().outgoing.len(), 1);
}
