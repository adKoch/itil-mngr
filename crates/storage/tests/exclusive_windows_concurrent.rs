//! TSK-050: two connections to one file writing the same window at once; the check shares the write's
//! transaction, so exactly one is written.

#[path = "exclusive_support.rs"]
mod exclusive_support;

use std::path::Path;
use std::sync::{Arc, Barrier};
use std::thread;

use exclusive_support::*;
use kernel::Record;
use storage::{Database, StorageError};
use tempfile::TempDir;

#[test]
fn of_two_writers_reserving_the_same_window_exactly_one_is_written() {
    for _ in 0..20 {
        let folder = TempDir::new().unwrap();
        drop(database_with_exclusive_rule(&folder));

        let results = reserve_at_once(&database_path(&folder));

        let written = results.iter().filter(|result| result.is_ok()).count();
        let refused = results.iter().filter(|result| is_conflict(result)).count();
        assert_eq!((written, refused), (1, 1), "{results:?}");
    }
}

/// Each writer opens its own connection first, then both create at the same moment.
fn reserve_at_once(path: &Path) -> Vec<Result<Record, StorageError>> {
    let start_together = Arc::new(Barrier::new(2));
    let writers: Vec<_> = (0..2)
        .map(|_| {
            let (path, start_together) = (path.to_path_buf(), Arc::clone(&start_together));
            thread::spawn(move || {
                let mut database = Database::open(&path).unwrap();
                start_together.wait();
                reserve(&mut database, "DB-3", ("10:00", "12:00"))
            })
        })
        .collect();
    writers
        .into_iter()
        .map(|writer| writer.join().unwrap())
        .collect()
}

fn is_conflict(result: &Result<Record, StorageError>) -> bool {
    matches!(result, Err(StorageError::WindowConflict { .. }))
}
