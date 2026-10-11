//! `itil record`: built by TSK-012; until then the group only says it is not built.

use clap::Args as ClapArgs;

use crate::context::Context;
use crate::failure::Failure;

#[derive(ClapArgs)]
pub struct Args {
    /// Accepted so that the usage is not an error; nothing is built yet
    #[arg(trailing_var_arg = true, allow_hyphen_values = true, hide = true)]
    _arguments: Vec<String>,
}

pub fn run(_args: Args, _context: &Context) -> Result<(), Failure> {
    Err(Failure::NotBuilt { group: "record" })
}
