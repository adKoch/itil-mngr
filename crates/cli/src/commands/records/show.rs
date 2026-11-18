use clap::Args as ClapArgs;
use kernel::FieldDefinition;
use storage::Database;

use super::output::RecordDetails;
use crate::context::Context;
use crate::failure::Failure;

#[derive(ClapArgs)]
pub struct Args {
    /// The record's key (CHG-1) or id
    record: String,
}

/// The type's fields come along so that only a datetime field prints as a time (TSK-060).
pub fn run(args: Args, context: &Context) -> Result<(), Failure> {
    let opened = context.open_database()?;
    let record = opened.database.record(&args.record)?;
    let fields = shown_fields(&opened.database, &record.type_key)?;
    let times = context.time_writer();
    context.print(&RecordDetails {
        record,
        fields,
        times,
    })
}

/// A record whose type is gone, or whose traits no longer give its fields, still shows: its fields then print as
/// stored, as JSON.
fn shown_fields(database: &Database, type_key: &str) -> Result<Vec<FieldDefinition>, Failure> {
    let catalog = database.type_catalog()?;
    let Some(record_type) = catalog.get(type_key) else {
        return Ok(Vec::new());
    };
    let library = database.trait_library()?;
    Ok(record_type.fields(&library).unwrap_or_default())
}
