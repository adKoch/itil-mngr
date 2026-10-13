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

/// Where the user who runs the command was named.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MeSource {
    Environment,
    Database,
}

/// The user who runs the command, and where that was said.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Me {
    pub user: String,
    pub source: MeSource,
}

impl Me {
    fn from(user: &str, source: MeSource) -> Self {
        Self {
            user: user.to_owned(),
            source,
        }
    }
}

/// What every command shares: where the database is, how to print, and the clock.
pub struct Context {
    options: GlobalOptions,
    environment: Environment,
    itil_user: Option<String>,
}

impl Context {
    pub fn new(options: GlobalOptions) -> Self {
        Self {
            options,
            environment: Environment::from_process(),
            itil_user: std::env::var("ITIL_USER").ok(),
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

    /// Who runs the command: `ITIL_USER`, then the database's `me` setting (REQ-002 §2.5). A blank value counts as
    /// unset. Me need not name a known user: it is only compared with the values records hold.
    pub fn me(&self, database: &Database) -> Result<Option<Me>, Failure> {
        if let Some(user) = self.me_from_environment() {
            return Ok(Some(Me::from(user, MeSource::Environment)));
        }
        let stored = database.settings()?.me;
        let user = stored.filter(|user| !user.trim().is_empty());
        Ok(user.map(|user| Me::from(&user, MeSource::Database)))
    }

    /// `ITIL_USER` when it is set and not blank.
    pub fn me_from_environment(&self) -> Option<&str> {
        self.itil_user
            .as_deref()
            .filter(|user| !user.trim().is_empty())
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
