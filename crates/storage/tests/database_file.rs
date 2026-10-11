use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::thread;

use storage::{Database, LATEST_VERSION};
use tempfile::TempDir;

fn database_path(folder: &TempDir) -> PathBuf {
    folder.path().join("nested/folder/itil.db")
}

fn take_numbers(path: &Path, type_name: &str, count: usize) -> Vec<u64> {
    let database = Database::open(path).unwrap();
    (0..count)
        .map(|_| database.take_next_number(type_name).unwrap())
        .collect()
}

#[test]
fn a_new_database_creates_its_folder_and_is_at_the_latest_schema() {
    let folder = TempDir::new().unwrap();
    let path = database_path(&folder);

    let database = Database::open(&path).unwrap();

    assert!(path.is_file());
    assert_eq!(database.schema_version().unwrap(), LATEST_VERSION);
}

#[test]
fn an_old_database_is_migrated_when_opened() {
    let folder = TempDir::new().unwrap();
    let path = folder.path().join("old.db");
    rusqlite::Connection::open(&path).unwrap(); // a file at version 0

    let database = Database::open(&path).unwrap();

    assert_eq!(database.schema_version().unwrap(), LATEST_VERSION);
}

#[test]
fn numbers_are_counted_per_type() {
    let folder = TempDir::new().unwrap();
    let database = Database::open(&database_path(&folder)).unwrap();

    let numbers: Vec<u64> = ["incident", "incident", "change"]
        .iter()
        .map(|type_name| database.take_next_number(type_name).unwrap())
        .collect();

    assert_eq!(numbers, [1, 2, 1]);
}

#[test]
fn numbers_continue_after_reopening_the_file() {
    let folder = TempDir::new().unwrap();
    let path = database_path(&folder);
    take_numbers(&path, "incident", 2);

    assert_eq!(take_numbers(&path, "incident", 1), [3]);
}

#[test]
fn concurrent_connections_never_get_the_same_number() {
    // Each round races on a brand new file: opening it concurrently is where WAL and migration collide.
    for _ in 0..30 {
        let folder = TempDir::new().unwrap();
        assert_two_workers_get_distinct_numbers(&database_path(&folder));
    }
}

fn assert_two_workers_get_distinct_numbers(path: &Path) {
    let workers: Vec<_> = (0..2)
        .map(|_| {
            let path = path.to_path_buf();
            thread::spawn(move || take_numbers(&path, "incident", 100))
        })
        .collect();
    let numbers: Vec<u64> = workers
        .into_iter()
        .flat_map(|worker| worker.join().unwrap())
        .collect();

    let distinct: HashSet<u64> = numbers.iter().copied().collect();
    assert_eq!(numbers.len(), 200);
    assert_eq!(distinct.len(), 200);
}
