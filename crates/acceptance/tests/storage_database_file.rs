//! TSK-004: locating, creating and migrating the database file, and numbering per type.

mod support;

use std::collections::HashSet;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use rusqlite::Connection;
use storage::{Database, Environment, LATEST_VERSION, resolve_database_path};
use support::temporary_database_path;

fn environment(itil_db: Option<&str>, xdg: Option<&str>, home: Option<&str>) -> Environment {
    let text = |value: Option<&str>| value.map(OsString::from);
    Environment {
        itil_db: text(itil_db),
        xdg_data_home: text(xdg),
        home: text(home),
    }
}

#[test]
fn test_without_options_the_path_is_under_home_local_share() {
    let path = resolve_database_path(None, &environment(None, None, Some("/home/ann"))).unwrap();
    assert_eq!(
        path,
        PathBuf::from("/home/ann/.local/share/itil-mngr/itil.db")
    );
}

#[test]
fn test_xdg_data_home_is_respected_when_set() {
    let env = environment(None, Some("/data"), Some("/home/ann"));
    let path = resolve_database_path(None, &env).unwrap();
    assert_eq!(path, PathBuf::from("/data/itil-mngr/itil.db"));
}

#[test]
fn test_itil_db_beats_the_default_and_an_explicit_path_beats_itil_db() {
    let env = environment(Some("/env/itil.db"), Some("/data"), Some("/home/ann"));
    assert_eq!(
        resolve_database_path(None, &env).unwrap(),
        PathBuf::from("/env/itil.db")
    );
    let explicit = resolve_database_path(Some(Path::new("/flag/itil.db")), &env).unwrap();
    assert_eq!(explicit, PathBuf::from("/flag/itil.db"));
}

#[test]
fn test_opening_a_missing_path_creates_folder_and_file_at_the_latest_schema() {
    let (_folder, path) = temporary_database_path();
    assert!(!path.parent().unwrap().exists());
    let database = Database::open(&path).unwrap();
    assert!(path.is_file());
    assert_eq!(database.schema_version().unwrap(), LATEST_VERSION);
}

fn create_database_at_version_one(path: &Path) {
    let connection = Connection::open(path).unwrap();
    let first_migration = include_str!("../../storage/src/migrations/0001_initial.sql");
    connection.execute_batch(first_migration).unwrap();
    connection.pragma_update(None, "user_version", 1).unwrap();
}

#[test]
fn test_an_old_database_gets_the_missing_migrations_once_and_keeps_its_content() {
    let (folder, _) = temporary_database_path();
    let path = folder.path().join("old.db");
    create_database_at_version_one(&path);
    let database = Database::open(&path).unwrap();
    assert_eq!(database.schema_version().unwrap(), LATEST_VERSION);
    assert_eq!(database.take_next_number("incident").unwrap(), 1);
    drop(database);
    let reopened = Database::open(&path).unwrap();
    assert_eq!(reopened.schema_version().unwrap(), LATEST_VERSION);
    assert_eq!(reopened.take_next_number("incident").unwrap(), 2);
}

#[test]
fn test_an_old_database_keeps_counters_written_before_the_migration() {
    let (folder, _) = temporary_database_path();
    let path = folder.path().join("old.db");
    create_database_at_version_one(&path);
    let connection = Connection::open(&path).unwrap();
    connection
        .execute(
            "INSERT INTO type_counters (type, last_number) VALUES ('incident', 41)",
            [],
        )
        .unwrap();
    drop(connection);
    let database = Database::open(&path).unwrap();
    assert_eq!(database.take_next_number("incident").unwrap(), 42);
}

#[test]
fn test_numbers_are_counted_per_type() {
    let (_folder, path) = temporary_database_path();
    let database = Database::open(&path).unwrap();
    let taken: Vec<u64> = ["incident", "incident", "change"]
        .iter()
        .map(|type_key| database.take_next_number(type_key).unwrap())
        .collect();
    assert_eq!(taken, [1, 2, 1]);
}

#[test]
fn test_numbers_continue_after_reopening_the_file() {
    let (_folder, path) = temporary_database_path();
    Database::open(&path)
        .unwrap()
        .take_next_number("incident")
        .unwrap();
    let again = Database::open(&path).unwrap();
    assert_eq!(again.take_next_number("incident").unwrap(), 2);
}

const WORKER_PATH_VARIABLE: &str = "ITIL_ACCEPTANCE_WORKER_DB";
const NUMBERS_PER_PROCESS: usize = 100;

/// Runs as a child process of the concurrency test; without the variable it does nothing.
#[test]
fn worker_takes_incident_numbers_and_prints_them() {
    let Some(path) = std::env::var_os(WORKER_PATH_VARIABLE) else {
        return;
    };
    let database = Database::open(Path::new(&path)).unwrap();
    for _ in 0..NUMBERS_PER_PROCESS {
        println!("NUMBER {}", database.take_next_number("incident").unwrap());
    }
}

fn start_worker(path: &Path) -> std::process::Child {
    Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "worker_takes_incident_numbers_and_prints_them",
            "--nocapture",
        ])
        .env(WORKER_PATH_VARIABLE, path)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap()
}

fn numbers_printed_by(worker: std::process::Child) -> Vec<u64> {
    let output = worker.wait_with_output().unwrap();
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "worker failed: {stderr}");
    let stdout = String::from_utf8(output.stdout).unwrap();
    let numbers = stdout
        .lines()
        .filter_map(|line| line.strip_prefix("NUMBER "));
    numbers.map(|number| number.parse().unwrap()).collect()
}

#[test]
fn test_two_processes_on_a_new_file_take_200_distinct_numbers_without_failing() {
    let (_folder, path) = temporary_database_path();
    let workers = [start_worker(&path), start_worker(&path)];
    let taken: Vec<u64> = workers.into_iter().flat_map(numbers_printed_by).collect();
    let distinct: HashSet<u64> = taken.iter().copied().collect();
    assert_eq!(taken.len(), 2 * NUMBERS_PER_PROCESS);
    assert_eq!(distinct.len(), 2 * NUMBERS_PER_PROCESS);
    assert_eq!(
        distinct.iter().max(),
        Some(&(2 * NUMBERS_PER_PROCESS as u64))
    );
}
