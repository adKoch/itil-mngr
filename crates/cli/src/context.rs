use std::io::{self, Write};
use std::path::PathBuf;

use storage::{Database, Environment, resolve_database_path};

use crate::failure::Failure;
use crate::report::Report;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Format {
    Human,
    Json,
}

/// What the global options say about the database and the output.
pub struct DatabaseOptions {
    pub explicit_path: Option<PathBuf>,
    pub format: Format,
}

/// A database file that is open, with the path it was found at.
pub struct OpenDatabase {
    pub path: PathBuf,
    pub database: Database,
}

/// What every command shares: where the database is, how to print, and the clock.
pub struct Context {
    options: DatabaseOptions,
    environment: Environment,
}

impl Context {
    pub fn new(options: DatabaseOptions) -> Self {
        Self {
            options,
            environment: Environment::from_process(),
        }
    }

    /// Finds the file (`--db`, `ITIL_DB`, default path; ADR-009), creates and migrates it.
    pub fn open_database(&self) -> Result<OpenDatabase, Failure> {
        let explicit = self.options.explicit_path.as_deref();
        let path = resolve_database_path(explicit, &self.environment)?;
        let database = Database::open(&path)?;
        Ok(OpenDatabase { path, database })
    }

    /// The time handed to the kernel; the kernel never reads the clock (ADR-008).
    // Used by the commands that change data (TSK-010 and later).
    #[allow(dead_code)]
    pub fn now(&self) -> String {
        jiff::Timestamp::now().to_string()
    }

    pub fn print(&self, report: &impl Report) -> Result<(), Failure> {
        let text = match self.options.format {
            Format::Human => report.human(),
            Format::Json => report.json().to_string(),
        };
        writeln!(io::stdout(), "{text}")?;
        Ok(())
    }

    pub fn print_failure(&self, failure: &Failure) -> io::Result<()> {
        let text = match self.options.format {
            Format::Human => failure.human(),
            Format::Json => failure.json().to_string(),
        };
        writeln!(io::stderr(), "{text}")
    }
}
