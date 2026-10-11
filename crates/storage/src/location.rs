use std::ffi::OsString;
use std::path::{Path, PathBuf};

use crate::StorageError;

const RELATIVE_DEFAULT: &str = "itil-mngr/itil.db";

/// The environment variables that decide where the database is, read once so resolving stays testable.
#[derive(Debug, Default, Clone)]
pub struct Environment {
    pub itil_db: Option<OsString>,
    pub xdg_data_home: Option<OsString>,
    pub home: Option<OsString>,
}

impl Environment {
    pub fn from_process() -> Self {
        Self {
            itil_db: std::env::var_os("ITIL_DB"),
            xdg_data_home: std::env::var_os("XDG_DATA_HOME"),
            home: std::env::var_os("HOME"),
        }
    }
}

/// Picks the database path: the explicit path, then `ITIL_DB`, then the XDG data folder (REQ-001).
pub fn resolve_database_path(
    explicit: Option<&Path>,
    environment: &Environment,
) -> Result<PathBuf, StorageError> {
    if let Some(path) = explicit {
        return Ok(path.to_path_buf());
    }
    if let Some(path) = non_empty(&environment.itil_db) {
        return Ok(path);
    }
    default_path(environment)
}

fn default_path(environment: &Environment) -> Result<PathBuf, StorageError> {
    if let Some(data_home) = non_empty(&environment.xdg_data_home) {
        return Ok(data_home.join(RELATIVE_DEFAULT));
    }
    let home = non_empty(&environment.home).ok_or(StorageError::NoHomeDirectory)?;
    Ok(home.join(".local/share").join(RELATIVE_DEFAULT))
}

/// An empty variable counts as unset, as the XDG specification says.
fn non_empty(value: &Option<OsString>) -> Option<PathBuf> {
    value
        .as_ref()
        .filter(|text| !text.is_empty())
        .map(PathBuf::from)
}

#[cfg(test)]
mod tests;
