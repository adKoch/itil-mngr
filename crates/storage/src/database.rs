use std::path::Path;
use std::thread;
use std::time::{Duration, Instant};

use rusqlite::{Connection, ErrorCode};

use crate::{StorageError, migrations};

/// Long enough for another `itil` process to finish its write.
const BUSY_TIMEOUT: Duration = Duration::from_secs(30);
const WAL_RETRY_PAUSE: Duration = Duration::from_millis(5);

/// One connection to the database file, migrated to the latest schema.
#[derive(Debug)]
pub struct Database {
    pub(crate) connection: Connection,
    created_file: bool,
}

impl Database {
    /// Opens the file (creating it and its folder if missing) and migrates it.
    pub fn open(path: &Path) -> Result<Self, StorageError> {
        create_parent_folder(path)?;
        let created_file = !path.exists();
        let mut connection = Connection::open(path)?;
        connection.busy_timeout(BUSY_TIMEOUT)?;
        enable_write_ahead_log(&connection)?;
        migrations::migrate(&mut connection)?;
        Ok(Self {
            connection,
            created_file,
        })
    }

    /// Whether this `open` created the file, so the caller knows to give it its pack. Two processes
    /// opening one missing file at once may both see it missing; the second pack is then refused, its
    /// keys being present already.
    pub fn created_file(&self) -> bool {
        self.created_file
    }

    /// The schema version stored in the file; the latest one after `open`.
    pub fn schema_version(&self) -> Result<usize, StorageError> {
        migrations::schema_version(&self.connection)
    }
}

/// SQLite refuses the switch to WAL at once, ignoring the busy timeout, while another connection
/// has a new file open in rollback mode; so the switch is retried until the deadline.
fn enable_write_ahead_log(connection: &Connection) -> Result<(), StorageError> {
    let deadline = Instant::now() + BUSY_TIMEOUT;
    loop {
        match switch_to_write_ahead_log(connection) {
            Err(error) if is_busy(&error) && Instant::now() < deadline => {
                thread::sleep(WAL_RETRY_PAUSE);
            }
            result => return Ok(result?),
        }
    }
}

fn switch_to_write_ahead_log(connection: &Connection) -> rusqlite::Result<()> {
    // The pragma answers with a row, so it is queried.
    connection.query_row("PRAGMA journal_mode = WAL", [], |_| Ok(()))
}

fn is_busy(error: &rusqlite::Error) -> bool {
    error.sqlite_error_code() == Some(ErrorCode::DatabaseBusy)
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
