//! `itil builtin`: the modes of the built-in traits scope, assignment and due (REQ-002 §2.1, TSK-033). The kernel
//! decides which mode a trait may take; storage keeps it and logs the change.

use clap::{Args as ClapArgs, Subcommand};
use kernel::{BuiltinMode, BuiltinModes, BuiltinTrait};
use serde_json::{Value, json};
use storage::BuiltinModeError;

use crate::context::Context;
use crate::failure::Failure;
use crate::report::Report;

#[derive(ClapArgs)]
pub struct Args {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Show the mode of each built-in trait
    List,
    /// Turn a built-in trait off, on or enforced
    Set {
        /// scope, assignment or due
        #[arg(value_parser = builtin_named)]
        builtin: BuiltinTrait,
        /// off, on or enforced
        #[arg(value_parser = mode_named)]
        mode: BuiltinMode,
    },
}

pub fn run(args: Args, context: &Context) -> Result<(), Failure> {
    match args.command {
        Command::List => list(context),
        Command::Set { builtin, mode } => set(builtin, mode, context),
    }
}

/// A refusal of the kernel (scope enforced) is the owner's input; a storage failure stays one.
pub fn mode_failure(error: BuiltinModeError) -> Failure {
    match error {
        BuiltinModeError::Storage(cause) => Failure::Refused(cause),
        refused => Failure::rejected(refused.to_string(), Vec::new()),
    }
}

fn list(context: &Context) -> Result<(), Failure> {
    let opened = context.open_database()?;
    context.print(&ModeList(opened.database.builtin_modes()?))
}

fn set(builtin: BuiltinTrait, mode: BuiltinMode, context: &Context) -> Result<(), Failure> {
    let mut opened = context.open_database()?;
    let change = opened
        .database
        .set_builtin_mode(builtin, mode, &context.now())
        .map_err(mode_failure)?;
    context.print(&ModeSet {
        builtin,
        mode,
        changed: change.is_some(),
    })
}

fn builtin_named(name: &str) -> Result<BuiltinTrait, String> {
    BuiltinTrait::named(name).ok_or_else(|| one_of(BuiltinTrait::ALL.map(BuiltinTrait::name)))
}

fn mode_named(name: &str) -> Result<BuiltinMode, String> {
    BuiltinMode::named(name).ok_or_else(|| one_of(BuiltinMode::ALL.map(BuiltinMode::name)))
}

fn one_of(names: [&str; 3]) -> String {
    format!("expected one of {}", names.join(", "))
}

struct ModeList(BuiltinModes);

impl Report for ModeList {
    fn human(&self) -> String {
        let width = BuiltinTrait::ALL
            .iter()
            .map(|builtin| builtin.name().len())
            .max()
            .unwrap_or(0);
        let rows: Vec<String> = BuiltinTrait::ALL
            .iter()
            .map(|builtin| format!("{:width$}  {}", builtin.name(), self.0.mode_of(*builtin)))
            .collect();
        rows.join("\n")
    }

    fn json(&self) -> Value {
        json!({ "builtin": self.0 })
    }
}

struct ModeSet {
    builtin: BuiltinTrait,
    mode: BuiltinMode,
    changed: bool,
}

impl Report for ModeSet {
    fn human(&self) -> String {
        let outcome = if self.changed {
            "is now"
        } else {
            "was already"
        };
        format!("{} {outcome} {}", self.builtin, self.mode)
    }

    fn json(&self) -> Value {
        json!({ "builtin": self.builtin, "mode": self.mode, "changed": self.changed })
    }
}
