//! Creating a database file whole or not at all. The file is built under a draft name next to the
//! target and appears under its own name only once its contents are complete, so an interrupted
//! first command never leaves a file that later commands would take for a finished one.

use std::ffi::OsString;
use std::io;
use std::path::{Path, PathBuf};

use kernel::BuiltinMode;
use storage::{Database, IndexError, PackError};

use super::{BUILTINS_ON, INDEXED_FIELDS, itil_pack, itil_views};
use crate::commands::builtin::mode_failure;
use crate::failure::Failure;

/// What a new database file starts with.
#[derive(Clone, Copy)]
pub enum Contents {
    ItilPack,
    Empty,
}

/// Whether the file was created, or another one was already at the path (which is then left alone).
#[derive(Debug, PartialEq, Eq)]
pub enum Creation {
    Created,
    AlreadyThere,
}

/// Creates the file at `path` with `contents`, unless a file is already there. `at` is the time of the
/// pack's events.
pub fn create_database(path: &Path, contents: Contents, at: &str) -> Result<Creation, Failure> {
    let draft = draft_path(path);
    discard(&draft);
    let created = fill(&draft, contents, at).and_then(|()| publish(&draft, path));
    discard(&draft);
    created
}

/// The process id keeps two processes creating the same file apart.
fn draft_path(path: &Path) -> PathBuf {
    let mut name = path.file_name().map(OsString::from).unwrap_or_default();
    name.push(format!(".creating-{}", std::process::id()));
    path.with_file_name(name)
}

fn fill(draft: &Path, contents: Contents, at: &str) -> Result<(), Failure> {
    let mut database = Database::open(draft)?;
    if let Contents::ItilPack = contents {
        database.load_pack(&itil_pack(), at).map_err(pack_failure)?;
        for builtin in BUILTINS_ON {
            database
                .set_builtin_mode(builtin, BuiltinMode::On, at)
                .map_err(mode_failure)?;
        }
        for view in itil_views() {
            database.add_view(view, at)?;
        }
        for field in INDEXED_FIELDS {
            database.add_index(field).map_err(index_failure)?;
        }
    }
    drop(database);
    ensure_written_to_main_file(draft)
}

fn pack_failure(error: PackError) -> Failure {
    match error {
        PackError::Storage(cause) => Failure::Refused(cause),
        refused => Failure::rejected(refused.to_string(), Vec::new()),
    }
}

fn index_failure(error: IndexError) -> Failure {
    match error {
        IndexError::Storage(cause) => Failure::Refused(cause),
        refused => Failure::rejected(refused.to_string(), Vec::new()),
    }
}

/// Closing the last connection moves the write-ahead log into the file and deletes the log; only the
/// file is published, so a log left behind would mean contents left behind.
fn ensure_written_to_main_file(draft: &Path) -> Result<(), Failure> {
    if companion(draft, "-wal").exists() {
        return Err(Failure::rejected(
            format!(
                "cannot finish creating {}: its log was not written back",
                draft.display()
            ),
            Vec::new(),
        ));
    }
    Ok(())
}

/// A hard link never replaces a file, unlike a rename, so a file another process published first wins.
fn publish(draft: &Path, path: &Path) -> Result<Creation, Failure> {
    match std::fs::hard_link(draft, path) {
        Ok(()) => Ok(Creation::Created),
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => Ok(Creation::AlreadyThere),
        Err(error) => Err(cannot_create(path, &error)),
    }
}

fn cannot_create(path: &Path, error: &io::Error) -> Failure {
    Failure::rejected(
        format!("cannot create {}: {error}", path.display()),
        Vec::new(),
    )
}

/// The draft is gone either way: published under its own name, or not wanted. A failure to remove it
/// leaves only a stray file beside the database, so it is not reported.
fn discard(draft: &Path) {
    for suffix in ["", "-wal", "-shm"] {
        let _ = std::fs::remove_file(companion(draft, suffix));
    }
}

fn companion(draft: &Path, suffix: &str) -> PathBuf {
    let mut name = draft.as_os_str().to_owned();
    name.push(suffix);
    PathBuf::from(name)
}
