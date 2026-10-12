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

/// The heading of every refused set, whether a value could not be read or the kernel refused the record.
const SET_REFUSED: &str = "the changes cannot be made";

pub fn set(args: SetArgs, context: &Context) -> Result<(), Failure> {
    check_change_count(&args)?;
    check_set_and_cleared(&args)?;
    let mut opened = context.open_database()?;
    let at = context.now();
    let edits = read_edits(&args, &opened.database, &at)?;
    let events = opened
        .database
        .change_fields(&args.record, edits, &at)
        .map_err(set_refused)?;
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

/// The clears are applied after the sets, so a field both set and cleared would silently end up cleared.
fn check_set_and_cleared(args: &SetArgs) -> Result<(), Failure> {
    let set_names: Vec<&str> = args
        .assignments
        .iter()
        .filter_map(|assignment| assignment.split_once('=').map(|(name, _)| name))
        .collect();
    let problems: Vec<String> = args
        .cleared
        .iter()
        .filter(|name| set_names.contains(&name.as_str()))
        .map(|name| format!("{name}: give either --set or --clear, not both"))
        .collect();
    if problems.is_empty() {
        return Ok(());
    }
    Err(Failure::rejected(SET_REFUSED, problems))
}

/// The kernel's refusal of the record under the same heading as an unreadable value.
fn set_refused(error: StorageError) -> Failure {
    match error {
        StorageError::Record(RecordError::Invalid { problems }) => Failure::rejected(
            SET_REFUSED,
            problems.iter().map(ToString::to_string).collect(),
        ),
        other => other.into(),
    }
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
    Err(Failure::rejected(SET_REFUSED, problems))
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
