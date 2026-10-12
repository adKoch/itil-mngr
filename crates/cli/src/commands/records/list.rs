//! `record list`: the types in catalog order, each type's records in key order as storage lists them.

use clap::Args as ClapArgs;
use kernel::RecordType;
use storage::Database;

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
}

pub fn run(args: Args, context: &Context) -> Result<(), Failure> {
    let opened = context.open_database()?;
    let database = &opened.database;
    let mut records = Vec::new();
    for record_type in types_to_list(database, &args)? {
        records.extend(database.records_of_type(&record_type.key)?);
    }
    if let Some(state) = &args.state {
        records.retain(|record| &record.state == state);
    }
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
