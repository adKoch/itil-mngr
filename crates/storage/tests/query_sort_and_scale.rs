mod support;

use std::time::{Duration, Instant};

use kernel::{FieldDefinition, FieldKind, NewRecord, Operand, Query, RecordType, Test, Workflow};
use serde_json::json;
use storage::Database;
use support::{T0, open};
use tempfile::TempDir;

/// Incidents with a priority and an impact.
fn database(folder: &TempDir) -> Database {
    let mut database = open(folder);
    let incident = RecordType::new("incident", "Incident", "INC", Workflow::chain(&["new"]))
        .with_field(FieldDefinition::new("priority", FieldKind::Number))
        .with_field(FieldDefinition::new("impact", FieldKind::Number));
    database.add_type(incident, T0).unwrap();
    database
}

fn create(database: &mut Database, draft: NewRecord, at: &str) -> String {
    database.create_record("incident", draft, at).unwrap().key
}

fn incident() -> NewRecord {
    NewRecord::new("", 0, "Incident")
}

fn queried(database: &Database, query: Query) -> Vec<String> {
    let records = database.query_records(&query).unwrap();
    records.into_iter().map(|record| record.key).collect()
}

#[test]
fn records_sorted_by_a_field_descending_come_highest_first_and_without_a_value_last() {
    let folder = TempDir::new().unwrap();
    let mut database = database(&folder);
    for priority in [3, 12, 1, 7, 10, 5, 2, 11, 9, 4, 8, 6] {
        create(
            &mut database,
            incident().with_field("priority", json!(priority)),
            T0,
        );
    }
    create(&mut database, incident(), T0);
    let priorities = |records: Vec<kernel::Record>| -> Vec<_> {
        records
            .iter()
            .map(|record| record.fields.get("priority").cloned())
            .collect()
    };

    let top = Query::new()
        .sorted_descending_by(Operand::field("priority"))
        .limited_to(10);
    let everything = Query::new().sorted_descending_by(Operand::field("priority"));

    let expected: Vec<_> = (3..=12)
        .rev()
        .map(|priority| Some(json!(priority)))
        .collect();
    assert_eq!(priorities(database.query_records(&top).unwrap()), expected);
    assert_eq!(
        priorities(database.query_records(&everything).unwrap()).last(),
        Some(&None)
    );
}

/// Twelve records updated an hour apart, created out of order; the newest ten come newest first.
#[test]
fn records_sorted_by_update_time_descending_are_limited_to_the_newest() {
    let folder = TempDir::new().unwrap();
    let mut database = database(&folder);
    let mut by_hour = Vec::new();
    for hour in [4, 0, 11, 7, 2, 9, 5, 10, 1, 8, 3, 6] {
        let key = create(
            &mut database,
            incident(),
            &format!("2026-10-13T{hour:02}:00:00Z"),
        );
        by_hour.push((hour, key));
    }
    by_hour.sort();

    let query = Query::new()
        .sorted_descending_by(Operand::Updated)
        .limited_to(10);

    let newest: Vec<String> = by_hour
        .into_iter()
        .rev()
        .take(10)
        .map(|(_, key)| key)
        .collect();
    assert_eq!(queried(&database, query), newest);
}

/// INC-1 to INC-10 have impact 1; INC-11 has impact 3 and is copied up to `count` records in one statement.
fn database_with_records(folder: &TempDir, count: usize) -> Database {
    let mut database = database(folder);
    for _ in 0..10 {
        create(&mut database, incident().with_field("impact", json!(1)), T0);
    }
    create(&mut database, incident().with_field("impact", json!(3)), T0);
    let connection = rusqlite::Connection::open(folder.path().join("itil.db")).unwrap();
    let copies = "WITH RECURSIVE copy(number) AS \
                  (SELECT 12 UNION ALL SELECT number + 1 FROM copy WHERE number < ?1) \
                  INSERT INTO records (id, key, type, number, title, description, state, created_at, \
                  updated_at, tags, fields) SELECT 'copy-' || copy.number, 'INC-' || copy.number, type, \
                  copy.number, title, description, state, created_at, updated_at, tags, fields \
                  FROM records, copy WHERE key = 'INC-11'";
    connection.execute(copies, [count]).unwrap();
    database
}

fn impact_one() -> Query {
    Query::new().with(Operand::field("impact"), Test::Eq(json!(1)))
}

#[test]
fn a_query_finds_the_10_matching_records_among_20000() {
    let folder = TempDir::new().unwrap();
    let database = database_with_records(&folder, 20_000);

    let matching = queried(&database, impact_one());

    let expected: Vec<String> = (1..=10).map(|number| format!("INC-{number}")).collect();
    assert_eq!(matching, expected);
}

/// How long the query and fetching every record took at their fastest.
struct Fastest {
    query: Duration,
    fetch: Duration,
}

/// The fastest of three runs each; the query and the fetch take turns, so load hits both.
fn fastest_query_and_fetch(database: &Database) -> Fastest {
    let mut fastest = Fastest {
        query: Duration::MAX,
        fetch: Duration::MAX,
    };
    for _ in 0..3 {
        let started = Instant::now();
        database.query_records(&impact_one()).unwrap();
        fastest.query = fastest.query.min(started.elapsed());
        let started = Instant::now();
        database.all_records().unwrap();
        fastest.fetch = fastest.fetch.min(started.elapsed());
    }
    fastest
}

/// The query parses only the 10 records it returns, fetching all parses 20,000: about 15 times slower in a debug
/// build. 4 times leaves room for noise.
#[test]
fn a_query_matching_10_of_20000_records_is_faster_than_fetching_all() {
    let folder = TempDir::new().unwrap();
    let database = database_with_records(&folder, 20_000);

    let Fastest { query, fetch } = fastest_query_and_fetch(&database);

    assert!(
        query * 4 < fetch,
        "the query took {query:?}, fetching all {fetch:?}"
    );
}
