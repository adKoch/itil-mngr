use std::path::PathBuf;

/// Everything that can go wrong while opening, migrating or numbering.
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
}
