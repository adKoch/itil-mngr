use clap::Args as ClapArgs;
use kernel::{LocalNow, NewRecord};

use super::builtin_options::BuiltinOptions;
use super::lookup::fields_of;
use super::output::RecordSaved;
use super::values::{Assignment, read_assignments};
use crate::context::Context;
use crate::failure::Failure;

/// The heading of a create refused before the database is opened.
const CREATE_REFUSED: &str = "the record cannot be created";

#[derive(ClapArgs)]
pub struct Args {
    /// The key of the record type, for example change
    type_key: String,
    #[arg(long)]
    title: String,
    #[arg(long, default_value = "")]
    description: String,
    /// A tag; repeat the option for several
    #[arg(long = "tag")]
    tags: Vec<String>,
    #[command(flatten)]
    builtin: BuiltinOptions,
    /// A field value as name=value (lists are comma separated); repeat the option for several
    #[arg(long = "set", value_name = "NAME=VALUE")]
    assignments: Vec<String>,
}

pub fn run(args: Args, context: &Context) -> Result<(), Failure> {
    check_given_twice(&args)?;
    let local = context.local_now()?;
    let args = read_times(args, &local)?;
    let mut opened = context.open_database()?;
    let fields = fields_of(&opened.database, &args.type_key)?;
    let assignments = read_assignments(&args.assignments, &fields, &local)?;
    let draft = assignments
        .into_iter()
        .fold(new_record(&args), with_assignment);
    let record = opened
        .database
        .create_record(&args.type_key, draft, &context.now())?;
    context.print(&RecordSaved {
        line: record.key.clone(),
        record,
    })
}

/// A value given both by its option and by `--set` is refused before the database is opened.
fn check_given_twice(args: &Args) -> Result<(), Failure> {
    let problems = args.builtin.also_assigned(&args.assignments);
    if problems.is_empty() {
        return Ok(());
    }
    Err(Failure::rejected(CREATE_REFUSED, problems))
}

/// `--due` read as a typed time before the database is opened.
fn read_times(mut args: Args, local: &LocalNow) -> Result<Args, Failure> {
    args.builtin = args.builtin.read_times(local);
    match args.builtin.unreadable_due() {
        Some(problem) => Err(Failure::rejected(CREATE_REFUSED, vec![problem.to_owned()])),
        None => Ok(args),
    }
}

/// The title, description, tags and built-in options, then the `--set` values.
fn new_record(args: &Args) -> NewRecord {
    let mut draft = NewRecord::new("", 0, &args.title);
    draft.description.clone_from(&args.description);
    draft.tags.clone_from(&args.tags);
    args.builtin.given().fold(draft, |draft, (value, text)| {
        draft.with_builtin(value, text)
    })
}

fn with_assignment(draft: NewRecord, assignment: Assignment) -> NewRecord {
    match assignment {
        Assignment::Field { field, value } => draft.with_field(&field, value),
        Assignment::Builtin { value, text } => draft.with_builtin(value, &text),
    }
}
