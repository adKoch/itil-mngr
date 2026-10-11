use crate::context::Context;
use crate::failure::Failure;

use super::report::TraitDetail;

pub fn show_trait(context: &Context, key: &str) -> Result<(), Failure> {
    let library = context.open_database()?.database.trait_library()?;
    match library.get(key) {
        Some(found) => context.print(&TraitDetail::new(found)),
        None => Err(unknown_trait(key)),
    }
}

fn unknown_trait(key: &str) -> Failure {
    Failure::rejected(format!("there is no trait \"{key}\""), Vec::new())
}
