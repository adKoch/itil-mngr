use clap::Args as ClapArgs;
use kernel::NewRecord;

use super::lookup::fields_of;
use super::output::RecordSaved;
use super::values::read_assignments;
use crate::context::Context;
use crate::failure::Failure;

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
    /// A field value as name=value (lists are comma separated); repeat the option for several
    #[arg(long = "set", value_name = "NAME=VALUE")]
    assignments: Vec<String>,
}

pub fn run(args: Args, context: &Context) -> Result<(), Failure> {
    let mut opened = context.open_database()?;
    let fields = fields_of(&opened.database, &args.type_key)?;
    let assignments = read_assignments(&args.assignments, &fields)?;
    let mut draft = NewRecord::new("", 0, &args.title);
    draft.description = args.description;
    draft.tags = args.tags;
    for assignment in assignments {
        draft = draft.with_field(&assignment.field, assignment.value);
    }
    let record = opened
        .database
        .create_record(&args.type_key, draft, &context.now())?;
    context.print(&RecordSaved {
        line: record.key.clone(),
        record,
    })
}
