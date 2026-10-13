mod settings;

use std::path::Path;

use clap::{Args as ClapArgs, Subcommand};
use serde_json::{Value, json};
use storage::Setting;

use crate::context::{Context, Me};
use crate::failure::Failure;
use crate::pack::{Contents, Creation, create_database};
use crate::report::Report;

#[derive(ClapArgs)]
pub struct Args {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Show which database file is used and its schema version
    Info,
    /// Create the database file with the ITIL pack; refused when the file exists
    Init {
        /// Create it without traits and types
        #[arg(long)]
        empty: bool,
    },
    /// Store a local setting of the database; `me` names who runs the commands
    Set {
        /// The setting: me
        #[arg(value_parser = settings::setting_named)]
        setting: Setting,
        value: String,
    },
}

pub fn run(args: Args, context: &Context) -> Result<(), Failure> {
    match args.command {
        Command::Info => show_info(context),
        Command::Init { empty: false } => initialize(Contents::ItilPack, context),
        Command::Init { empty: true } => initialize(Contents::Empty, context),
        Command::Set { setting, value } => settings::set(setting, value, context),
    }
}

fn show_info(context: &Context) -> Result<(), Failure> {
    let opened = context.open_database()?;
    let info = DatabaseSummary {
        path: opened.path.display().to_string(),
        schema_version: opened.database.schema_version()?,
        me: context.me(&opened.database)?,
    };
    context.print(&info)
}

fn initialize(contents: Contents, context: &Context) -> Result<(), Failure> {
    let path = context.database_path()?;
    match create_database(&path, contents, &context.now())? {
        Creation::Created => context.print(&NewDatabase::new(&path, contents)),
        Creation::AlreadyThere => Err(already_there(&path)),
    }
}

fn already_there(path: &Path) -> Failure {
    let message = format!("{} already exists; nothing changed", path.display());
    Failure::rejected(message, Vec::new())
}

struct DatabaseSummary {
    path: String,
    schema_version: usize,
    me: Option<Me>,
}

impl Report for DatabaseSummary {
    fn human(&self) -> String {
        format!(
            "database: {}\nschema version: {}\n{}",
            self.path,
            self.schema_version,
            settings::me_line(self.me.as_ref())
        )
    }

    /// `me` is left out when nobody is named, so the object of 0.1 is unchanged then.
    fn json(&self) -> Value {
        let mut summary = json!({ "path": self.path, "schema_version": self.schema_version });
        if let Some(me) = &self.me {
            summary["me"] = json!(me.user);
        }
        summary
    }
}

struct NewDatabase {
    path: String,
    with_pack: bool,
}

impl NewDatabase {
    fn new(path: &Path, contents: Contents) -> Self {
        Self {
            path: path.display().to_string(),
            with_pack: matches!(contents, Contents::ItilPack),
        }
    }
}

impl Report for NewDatabase {
    fn human(&self) -> String {
        let contents = if self.with_pack {
            "with the ITIL pack"
        } else {
            "empty: no traits and no types"
        };
        format!("created {} {contents}", self.path)
    }

    fn json(&self) -> Value {
        json!({ "path": self.path, "created": true, "pack": self.with_pack })
    }
}
