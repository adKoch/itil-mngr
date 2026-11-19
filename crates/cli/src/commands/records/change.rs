//! `record set` and `record move`: each command is one storage call, so the kernel checks the whole record once
//! and a refusal saves nothing.

mod input;

use clap::Args as ClapArgs;
use kernel::{
    BuiltinRules, FieldDefinition, LocalNow, Record, RecordEdit, RecordError, RecordEvent, Schema,
};
use storage::{Database, StorageError};

use input::SET_REFUSED;
pub use input::SetArgs;

use super::builtin_options::given_as_known;
use super::lookup::record_type;
use super::output::RecordSaved;
use super::values::{Assignment, clear_edit, read_each_assignment};
use crate::context::Context;
use crate::failure::Failure;

#[derive(ClapArgs)]
pub struct MoveArgs {
    /// The record's key (CHG-1) or id
    record: String,
    /// The state to move to, for example authorize
    state: String,
}

/// When a set happens: the time it is saved at, and the time and zone typed times are read at.
struct SetTime {
    at: String,
    local: LocalNow,
}

impl SetTime {
    fn of(context: &Context) -> Result<Self, Failure> {
        Ok(SetTime {
            at: context.now(),
            local: context.local_now()?,
        })
    }
}

pub fn set(args: SetArgs, context: &Context) -> Result<(), Failure> {
    args.check()?;
    let time = SetTime::of(context)?;
    let args = args.read_times(&time.local);
    let mut opened = context.open_database()?;
    let edits = read_edits(&args, &opened.database, &time)?;
    let events = opened
        .database
        .change_record(&args.record, edits, &time.at)
        .map_err(set_refused)?;
    let record = opened.database.record(&args.record)?;
    context.print(&RecordSaved {
        line: format!("{} {}", record.key, outcome_of(&events)),
        record,
    })
}

fn outcome_of(events: &[RecordEvent]) -> &'static str {
    if events.is_empty() {
        "unchanged"
    } else {
        "updated"
    }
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

/// The title, description, tag and built-in edits, then the `--set` edits in their order, then the `--clear` ones.
/// When a value cannot be read (`--due` or `--set`) nothing is saved, but the kernel still checks the readable
/// edits, so the refusal lists every problem at once.
fn read_edits(
    args: &SetArgs,
    database: &Database,
    time: &SetTime,
) -> Result<Vec<RecordEdit>, Failure> {
    let record = database.record(&args.record)?;
    let schema = schema_of(database, &record)?;
    let read = read_each_assignment(&args.assignments, schema.fields(), &time.local);
    let edits = edits_in_order(args, read.readable, schema.fields());
    let mut problems = unreadable_of(args, read.unreadable);
    if problems.is_empty() {
        return Ok(edits);
    }
    let schema = with_builtin_rules(schema, database, &edits)?;
    problems.extend(problems_of(schema.change_record(&record, edits, &time.at)));
    Err(Failure::rejected(SET_REFUSED, problems))
}

/// The unreadable `--due` first, then the unreadable `--set` values: the order the edits apply in.
fn unreadable_of(args: &SetArgs, unreadable_sets: Vec<String>) -> Vec<String> {
    let due = args.unreadable_due().map(str::to_owned);
    due.into_iter().chain(unreadable_sets).collect()
}

fn edits_in_order(
    args: &SetArgs,
    readable: Vec<Assignment>,
    fields: &[FieldDefinition],
) -> Vec<RecordEdit> {
    let sets = readable.into_iter().map(Assignment::into_edit);
    let clears = args.cleared.iter().map(|name| clear_edit(name, fields));
    let mut edits = args.base_edits();
    edits.extend(sets.chain(clears));
    edits
}

fn schema_of(database: &Database, record: &Record) -> Result<Schema, Failure> {
    let record_type = record_type(database, &record.type_key)?;
    let library = database.trait_library()?;
    Schema::new(&record_type, &library).map_err(|error| StorageError::from(error).into())
}

/// The database's modes, so a value whose trait is off is named with the unreadable ones. Storage keeps the known
/// names to itself; the given ones count as known here, and storage checks them once the values can be read.
fn with_builtin_rules(
    schema: Schema,
    database: &Database,
    edits: &[RecordEdit],
) -> Result<Schema, Failure> {
    let rules = BuiltinRules {
        modes: database.builtin_modes()?,
        known: given_as_known(edits),
    };
    Ok(schema.with_builtin_rules(rules))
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
