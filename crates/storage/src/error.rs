use std::path::PathBuf;

use kernel::{RecordError, RelationError, TraitError, TypeError};

use crate::HeldWindow;

/// Everything that can go wrong while opening, migrating, numbering, reading or changing.
#[derive(Debug, thiserror::Error)]
pub enum StorageError {
    #[error(
        "cannot tell where the database is: set HOME, XDG_DATA_HOME or ITIL_DB, or pass a path"
    )]
    NoHomeDirectory,
    #[error("cannot create the database folder {path}: {source}")]
    CreateFolder {
        path: PathBuf,
        source: std::io::Error,
    },
    #[error("database error: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("the database has an invalid schema version ({0})")]
    InvalidSchemaVersion(i64),
    #[error("the database is at schema version {found}, newer than this tool knows ({known})")]
    SchemaTooNew { found: usize, known: usize },
    /// Stored JSON that the kernel's types refuse, for example because of an unknown key.
    #[error("the database holds JSON that cannot be read: {0}")]
    Json(#[from] serde_json::Error),
    #[error("the kernel refused the trait change: {0}")]
    Trait(#[from] TraitError),
    #[error("the kernel refused the type change: {0}")]
    Type(#[from] TypeError),
    #[error("the kernel refused the record change: {0}")]
    Record(#[from] RecordError),
    #[error("the kernel refused the link change: {0}")]
    Relation(#[from] RelationError),
    #[error("there is no type \"{0}\"")]
    UnknownType(String),
    #[error("there is no record \"{0}\"")]
    UnknownRecord(String),
    /// A conflict, apart from the kernel's refusals: the window overlaps open records with the same key under an
    /// exclusive-window rule (REQ-003 §2.1). Every such record is named, in the order found.
    #[error("the window overlaps open records with the same key: {}", list(.held))]
    WindowConflict { held: Vec<HeldWindow> },
}

fn list(held: &[HeldWindow]) -> String {
    let named: Vec<String> = held.iter().map(HeldWindow::to_string).collect();
    named.join(", ")
}
