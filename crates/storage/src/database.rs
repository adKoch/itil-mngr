use std::path::Path;
use std::time::Duration;

use rusqlite::Connection;

use crate::{StorageError, migrations};

/// Long enough for another `itil` process to finish its write.
const BUSY_TIMEOUT: Duration = Duration::from_secs(30);

/// One connection to the database file, migrated to the latest schema.
#[derive(Debug)]
pub struct Database {
    pub(crate) connection: Connection,
}

impl Database {
    /// Opens the file (creating it and its folder if missing) and migrates it.
    pub fn open(path: &Path) -> Result<Self, StorageError> {
        create_parent_folder(path)?;
        let mut connection = Connection::open(path)?;
        connection.busy_timeout(BUSY_TIMEOUT)?;
        // WAL lets readers and one writer work at once; the pragma answers with a row, so it is queried.
        connection.query_row("PRAGMA journal_mode = WAL", [], |_| Ok(()))?;
        migrations::migrate(&mut connection)?;
        Ok(Self { connection })
    }

    pub fn schema_version(&self) -> Result<usize, StorageError> {
        migrations::schema_version(&self.connection)
    }
}

fn create_parent_folder(path: &Path) -> Result<(), StorageError> {
    let Some(folder) = path
        .parent()
        .filter(|folder| !folder.as_os_str().is_empty())
    else {
        return Ok(());
    };
    std::fs::create_dir_all(folder).map_err(|source| StorageError::CreateFolder {
        path: folder.to_path_buf(),
        source,
    })
}
