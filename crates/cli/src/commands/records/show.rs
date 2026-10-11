use clap::Args as ClapArgs;

use super::output::RecordDetails;
use crate::context::Context;
use crate::failure::Failure;

#[derive(ClapArgs)]
pub struct Args {
    /// The record's key (CHG-1) or id
    record: String,
}

pub fn run(args: Args, context: &Context) -> Result<(), Failure> {
    let opened = context.open_database()?;
    let record = opened.database.record(&args.record)?;
    context.print(&RecordDetails(record))
}
