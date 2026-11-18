//! `itil trait`: list, show, add, edit, remove and restore traits (REQ-001 §2.2, §2.6, ADR-005).

mod file;
mod removal;
mod report;
mod restore;
mod show;

use std::path::{Path, PathBuf};

use clap::{Args as ClapArgs, Subcommand};
use kernel::{Trait, TraitEdit, TraitLibrary};

use crate::context::Context;
use crate::failure::Failure;

use self::file::read_trait_file;
use self::report::TraitList;

#[derive(ClapArgs)]
pub struct Args {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// List the traits with their origin
    List,
    /// Show the fields, kinds and checks of a trait
    Show { key: String },
    /// Add a custom trait from a TOML file (or a JSON file ending in .json)
    Add { file: PathBuf },
    /// Edit a custom trait from a file: change its name or description, or add optional fields
    Edit { file: PathBuf },
    /// Show what removing a custom trait would do; with --yes, remove it
    Remove {
        key: String,
        /// Carry out the removal instead of only showing its impact
        #[arg(long)]
        yes: bool,
    },
    /// Show what undoing the last removal of a trait would do; with --yes, restore it with its values
    Restore {
        key: String,
        /// Carry out the restore instead of only showing its impact
        #[arg(long)]
        yes: bool,
    },
}

pub fn run(args: Args, context: &Context) -> Result<(), Failure> {
    match args.command {
        Command::List => list_traits(context),
        Command::Show { key } => show::show_trait(context, &key),
        Command::Add { file } => add_trait(context, &file),
        Command::Edit { file } => edit_trait(context, &file),
        Command::Remove { key, yes: false } => removal::show_impact(context, &key),
        Command::Remove { key, yes: true } => removal::remove(context, &key),
        Command::Restore { key, yes: false } => restore::show_impact(context, &key),
        Command::Restore { key, yes: true } => restore::restore(context, &key),
    }
}

fn list_traits(context: &Context) -> Result<(), Failure> {
    let library = context.open_database()?.database.trait_library()?;
    context.print(&TraitList::new(library.traits()))
}

fn add_trait(context: &Context, path: &Path) -> Result<(), Failure> {
    let new_trait = read_trait_file(path)?;
    let mut opened = context.open_database()?;
    let key = new_trait.key.clone();
    opened.database.add_trait(new_trait, &context.now())?;
    show::show_trait(context, &key)
}

fn edit_trait(context: &Context, path: &Path) -> Result<(), Failure> {
    let edited = read_trait_file(path)?;
    let edit = TraitEdit {
        name: Some(edited.name.clone()),
        description: Some(edited.description.clone()),
        fields: Some(edited.fields.clone()),
    };
    let mut opened = context.open_database()?;
    refuse_rule_change(&opened.database.trait_library()?, &edited)?;
    opened
        .database
        .edit_trait(&edited.key, edit, &context.now())?;
    show::show_trait(context, &edited.key)
}

/// `TraitEdit` cannot change the exclusive rule, so an edit file must hold the stored rule as it is (or none
/// when there is none); otherwise the change would be dropped without a sound (ADR-011).
fn refuse_rule_change(library: &TraitLibrary, edited: &Trait) -> Result<(), Failure> {
    match library.get(&edited.key) {
        Some(stored) if stored.exclusive != edited.exclusive => Err(rule_changed(&edited.key)),
        _ => Ok(()),
    }
}

fn rule_changed(key: &str) -> Failure {
    Failure::rejected(
        format!(
            "exclusive window: trait edit cannot add, change or remove the rule of trait \"{key}\"; \
             the file must hold the stored rule unchanged"
        ),
        Vec::new(),
    )
}
