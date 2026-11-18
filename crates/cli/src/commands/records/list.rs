//! `record list`: the database filters, sorts and limits the records (REQ-002 §2.2, TSK-031); this command only
//! builds the `Query` and prints what storage selects, in key order unless `--sort` says otherwise.

mod filters;
mod reading;

use clap::Args as ClapArgs;
use kernel::{FieldDefinition, LocalNow, Query, Record, RecordType};
use storage::{Database, RecordQueryError};

use super::lookup::record_type;
use super::output::RecordList;
use crate::commands::views::saved_query;
use crate::context::Context;
use crate::failure::Failure;

/// The options a view replaces: its query says all of it.
const VIEW_REPLACES: [&str; 13] = [
    "type_key",
    "state",
    "trait_key",
    "filters",
    "category",
    "tag",
    "assignee",
    "unassigned",
    "scope",
    "due_before",
    "text",
    "sort",
    "limit",
];

#[derive(ClapArgs)]
pub struct Args {
    /// Run this saved view (`itil view list`) instead of filters
    #[arg(long, value_name = "VIEW", conflicts_with_all = VIEW_REPLACES)]
    view: Option<String>,
    /// Only records of this type
    #[arg(long = "type", value_name = "TYPE")]
    type_key: Option<String>,
    /// Only records in this state
    #[arg(long)]
    state: Option<String>,
    /// Only records of types that use this trait
    #[arg(long = "trait", value_name = "TRAIT")]
    trait_key: Option<String>,
    // Boxed: the options are many, and `record list` would make every command variant as large (clippy).
    #[command(flatten)]
    filters: Box<filters::FilterArgs>,
}

pub fn run(args: Args, context: &Context) -> Result<(), Failure> {
    args.filters.check_bounds()?;
    let opened = context.open_database()?;
    let database = &opened.database;
    let records = match &args.view {
        Some(view) => records_of_view(database, view, context)?,
        None => filtered_records(database, &args, &context.local_now()?)?,
    };
    context.print(&RecordList(records))
}

/// The view's query as stored, with me put in (TSK-038).
fn records_of_view(
    database: &Database,
    view: &str,
    context: &Context,
) -> Result<Vec<Record>, Failure> {
    let query = saved_query(database, view, context)?;
    database.query_records(&query).map_err(refusal)
}

/// The filters' typed times (`--due-before +2h`) are read at `local`.
fn filtered_records(
    database: &Database,
    args: &Args,
    local: &LocalNow,
) -> Result<Vec<Record>, Failure> {
    let reached = types_to_list(database, args)?;
    if reached.is_empty() {
        return Ok(Vec::new());
    }
    let fields = fields_of_types(database, &reached)?;
    let query = args
        .filters
        .narrow(query_of(args, &reached), &fields, local)?;
    database.query_records(&query).map_err(refusal)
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
fn query_of(args: &Args, reached: &[RecordType]) -> Query {
    let mut query = Query::new();
    if args.type_key.is_some() || args.trait_key.is_some() {
        query.types = reached.iter().map(|reached| reached.key.clone()).collect();
    }
    query.states = args.state.iter().cloned().collect();
    query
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
