//! `record list`: the database filters, sorts and limits the records (REQ-002 §2.2, TSK-031); this command only
//! builds the `Query` and prints what storage selects, in key order unless `--sort` says otherwise.

mod filters;
mod reading;

use clap::Args as ClapArgs;
use kernel::{FieldDefinition, Query, RecordType};
use storage::{Database, RecordQueryError};

use super::lookup::record_type;
use super::output::RecordList;
use crate::context::Context;
use crate::failure::Failure;

#[derive(ClapArgs)]
pub struct Args {
    /// Only records of this type
    #[arg(long = "type", value_name = "TYPE")]
    type_key: Option<String>,
    /// Only records in this state
    #[arg(long)]
    state: Option<String>,
    /// Only records of types that use this trait
    #[arg(long = "trait", value_name = "TRAIT")]
    trait_key: Option<String>,
    #[command(flatten)]
    filters: filters::FilterArgs,
}

pub fn run(args: Args, context: &Context) -> Result<(), Failure> {
    args.filters.check_bounds()?;
    let opened = context.open_database()?;
    let database = &opened.database;
    let reached = types_to_list(database, &args)?;
    if reached.is_empty() {
        return context.print(&RecordList(Vec::new()));
    }
    let query = query_of(database, &args, &reached)?;
    let records = database.query_records(&query).map_err(refusal)?;
    context.print(&RecordList(records))
}

fn types_to_list(database: &Database, args: &Args) -> Result<Vec<RecordType>, Failure> {
    let mut types = match &args.type_key {
        Some(type_key) => vec![record_type(database, type_key)?],
        None => database.type_catalog()?.types().to_vec(),
    };
    if let Some(trait_key) = &args.trait_key {
        check_trait_exists(database, trait_key)?;
        types.retain(|record_type| record_type.uses_trait(trait_key));
    }
    Ok(types)
}

fn check_trait_exists(database: &Database, trait_key: &str) -> Result<(), Failure> {
    match database.trait_library()?.get(trait_key) {
        Some(_) => Ok(()),
        None => Err(Failure::rejected(
            format!("there is no trait \"{trait_key}\""),
            Vec::new(),
        )),
    }
}

/// Names the types only when `--type` or `--trait` narrowed them; no types in a query means every type.
fn query_of(database: &Database, args: &Args, reached: &[RecordType]) -> Result<Query, Failure> {
    let mut query = Query::new();
    if args.type_key.is_some() || args.trait_key.is_some() {
        query.types = reached.iter().map(|reached| reached.key.clone()).collect();
    }
    query.states = args.state.iter().cloned().collect();
    let fields = fields_of_types(database, reached)?;
    args.filters.narrow(query, &fields)
}

/// The fields of every type reached, so `--where` and `--sort` read a name by its field's kind.
fn fields_of_types(
    database: &Database,
    reached: &[RecordType],
) -> Result<Vec<FieldDefinition>, Failure> {
    let library = database.trait_library()?;
    let mut fields = Vec::new();
    for record_type in reached {
        let of_type = record_type
            .fields(&library)
            .map_err(|error| Failure::rejected(error.to_string(), Vec::new()))?;
        fields.extend(of_type);
    }
    Ok(fields)
}

/// The kernel's refusal names the part of the query (`no type queried has a field "x"`), exit code 1.
fn refusal(error: RecordQueryError) -> Failure {
    match error {
        RecordQueryError::Refused(refused) => Failure::rejected(refused.to_string(), Vec::new()),
        RecordQueryError::Storage(storage) => Failure::Refused(storage),
    }
}
