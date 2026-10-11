//! `record set` and `record move`: each command is one storage call, so the kernel checks the whole record once
//! and a refusal saves nothing.

use clap::Args as ClapArgs;
use kernel::{FieldEdit, Record, RecordError, RecordEvent, Schema};
use storage::{Database, StorageError};

use super::lookup::record_type;
use super::output::RecordSaved;
use super::values::read_each_assignment;
use crate::context::Context;
use crate::failure::Failure;

/// The most `--set` and `--clear` one command takes, so the input stays bounded.
const MAX_CHANGES: usize = 100;

#[derive(ClapArgs)]
pub struct SetArgs {
    /// The record's key (CHG-1) or id
    record: String,
    /// A field value as name=value (lists are comma separated); may be given several times
    #[arg(long = "set", value_name = "NAME=VALUE")]
    assignments: Vec<String>,
    /// A field to clear; may be given several times
    #[arg(long = "clear", value_name = "NAME")]
    cleared: Vec<String>,
}

#[derive(ClapArgs)]
pub struct MoveArgs {
    /// The record's key (CHG-1) or id
    record: String,
    /// The state to move to, for example authorize
    state: String,
}

pub fn set(args: SetArgs, context: &Context) -> Result<(), Failure> {
    check_change_count(&args)?;
    let mut opened = context.open_database()?;
    let at = context.now();
    let edits = read_edits(&args, &opened.database, &at)?;
    let events = opened.database.change_fields(&args.record, edits, &at)?;
    let record = opened.database.record(&args.record)?;
    let outcome = if events.is_empty() {
        "unchanged"
    } else {
        "updated"
    };
    context.print(&RecordSaved {
        line: format!("{} {outcome}", record.key),
        record,
    })
}

pub fn move_to(args: MoveArgs, context: &Context) -> Result<(), Failure> {
    let mut opened = context.open_database()?;
    opened
        .database
        .move_record(&args.record, &args.state, &context.now())?;
    let record = opened.database.record(&args.record)?;
    context.print(&RecordSaved {
        line: format!("{} moved to {}", record.key, record.state),
        record,
    })
}

fn check_change_count(args: &SetArgs) -> Result<(), Failure> {
    let count = args.assignments.len() + args.cleared.len();
    if count == 0 {
        return Err(Failure::rejected(
            "give at least one --set or --clear",
            Vec::new(),
        ));
    }
    if count > MAX_CHANGES {
        return Err(Failure::rejected(
            format!("give at most {MAX_CHANGES} --set and --clear in one command, not {count}"),
            Vec::new(),
        ));
    }
    Ok(())
}

/// The `--set` edits in their order, then the `--clear` ones. When a value cannot be read nothing is saved, but
/// the kernel still checks the readable edits, so the refusal lists every problem at once.
fn read_edits(args: &SetArgs, database: &Database, at: &str) -> Result<Vec<FieldEdit>, Failure> {
    let record = database.record(&args.record)?;
    let schema = schema_of(database, &record)?;
    let read = read_each_assignment(&args.assignments, schema.fields());
    let edits: Vec<FieldEdit> = read
        .readable
        .into_iter()
        .map(|assignment| FieldEdit::set(&assignment.field, assignment.value))
        .chain(args.cleared.iter().map(|name| FieldEdit::clear(name)))
        .collect();
    if read.unreadable.is_empty() {
        return Ok(edits);
    }
    let mut problems = read.unreadable;
    problems.extend(problems_of(schema.change_fields(&record, edits, at)));
    Err(Failure::rejected("the changes cannot be made", problems))
}

fn schema_of(database: &Database, record: &Record) -> Result<Schema, Failure> {
    let record_type = record_type(database, &record.type_key)?;
    let library = database.trait_library()?;
    Schema::new(&record_type, &library).map_err(|error| StorageError::from(error).into())
}

/// What the kernel refused when it only checked the edits; nothing was saved.
fn problems_of(checked: Result<Vec<RecordEvent>, RecordError>) -> Vec<String> {
    match checked {
        Ok(_) => Vec::new(),
        Err(RecordError::Invalid { problems }) => {
            problems.iter().map(ToString::to_string).collect()
        }
        Err(error) => vec![error.to_string()],
    }
}
