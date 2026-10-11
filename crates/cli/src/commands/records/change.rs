//! `record set` and `record move`: each change is one storage call, so the kernel checks the whole record.

use clap::Args as ClapArgs;
use kernel::FieldEdit;
use storage::Database;

use super::lookup::fields_of;
use super::output::RecordSaved;
use super::values::read_assignments;
use crate::context::Context;
use crate::failure::Failure;

#[derive(ClapArgs)]
pub struct SetArgs {
    /// The record's key (CHG-1) or id
    record: String,
    /// A field value as name=value (lists are comma separated)
    #[arg(long = "set", value_name = "NAME=VALUE")]
    assignments: Vec<String>,
    /// A field to clear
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
    let mut opened = context.open_database()?;
    let edit = read_edit(&args, &opened.database)?;
    opened
        .database
        .change_field(&args.record, edit, &context.now())?;
    let record = opened.database.record(&args.record)?;
    context.print(&RecordSaved {
        line: format!("{} updated", record.key),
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

/// Storage changes one field per call and checks the record after it, so two changes could be refused for their
/// order or leave one saved; one change per command keeps a refusal all-or-nothing.
fn read_edit(args: &SetArgs, database: &Database) -> Result<FieldEdit, Failure> {
    if args.assignments.len() + args.cleared.len() != 1 {
        return Err(Failure::rejected(
            "change one field per command: give exactly one --set or --clear",
            Vec::new(),
        ));
    }
    match args.cleared.first() {
        Some(name) => Ok(FieldEdit::clear(name)),
        None => read_set_edit(args, database),
    }
}

fn read_set_edit(args: &SetArgs, database: &Database) -> Result<FieldEdit, Failure> {
    let record = database.record(&args.record)?;
    let fields = fields_of(database, &record.type_key)?;
    let mut assignments = read_assignments(&args.assignments, &fields)?;
    let assignment = assignments.remove(0);
    Ok(FieldEdit::set(&assignment.field, assignment.value))
}
