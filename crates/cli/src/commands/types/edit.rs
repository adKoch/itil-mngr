//! `itil type edit`: extends a stored type, pack types included (REQ-002 §2.8).

use crate::context::Context;
use crate::failure::Failure;

use super::report::TypeDetail;

/// Adds a library trait to the type; storage refuses an unknown type or trait and a clashing one.
pub fn add_trait(type_key: &str, trait_key: &str, context: &Context) -> Result<(), Failure> {
    let mut opened = context.open_database()?;
    let edited = opened
        .database
        .add_trait_to_type(type_key, trait_key, &context.now())?;
    context.print(&TypeDetail(edited))
}
