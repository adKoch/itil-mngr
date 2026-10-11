use std::io::{self, Write};
use std::path::PathBuf;

use storage::{Database, Environment, resolve_database_path};

use crate::failure::Failure;
use crate::pack::{Contents, create_database};
use crate::report::Report;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Format {
    Human,
    Json,
}

/// What the global options say about the database and the output.
pub struct GlobalOptions {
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
    options: GlobalOptions,
    environment: Environment,
}

impl Context {
    pub fn new(options: GlobalOptions) -> Self {
        Self {
            options,
            environment: Environment::from_process(),
        }
    }

    /// Finds the file and opens it; a missing file is created with the ITIL pack first (REQ-001 §2.7).
    /// A file that exists is only migrated: no trait or type is added to it.
    pub fn open_database(&self) -> Result<OpenDatabase, Failure> {
        let path = self.database_path()?;
        if !path.exists() {
            create_database(&path, Contents::ItilPack, &self.now())?;
        }
        let database = Database::open(&path)?;
        Ok(OpenDatabase { path, database })
    }

    /// Where the database file is: `--db`, `ITIL_DB`, then the default path (ADR-009).
    pub fn database_path(&self) -> Result<PathBuf, Failure> {
        let explicit = self.options.explicit_path.as_deref();
        Ok(resolve_database_path(explicit, &self.environment)?)
    }

    /// The time handed to the kernel; the kernel never reads the clock (ADR-008).
    pub fn now(&self) -> String {
        jiff::Timestamp::now().to_string()
    }

    pub fn print(&self, report: &impl Report) -> Result<(), Failure> {
        Ok(self.write_report(report, io::stdout())?)
    }

    pub fn print_failure(&self, failure: &Failure) -> io::Result<()> {
        self.write_report(failure, io::stderr())
    }

    fn write_report(&self, report: &impl Report, mut stream: impl Write) -> io::Result<()> {
        let text = match self.options.format {
            Format::Human => report.human(),
            Format::Json => report.json().to_string(),
        };
        writeln!(stream, "{text}")
    }
}
