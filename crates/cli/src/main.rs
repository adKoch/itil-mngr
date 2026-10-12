//! The `itil` binary: parses the command line and calls the kernel and storage (ADR-009).

mod cli;
mod commands;
mod context;
mod failure;
mod pack;
mod report;
mod toml_problem;

use std::process::ExitCode;

use clap::Parser;

use crate::cli::Cli;
use crate::context::Context;
use crate::failure::Failure;

fn main() -> ExitCode {
    let cli = Cli::parse();
    let context = Context::new(cli.global_options());
    match cli.command.run(&context) {
        Ok(()) => ExitCode::SUCCESS,
        Err(failure) => report_failure(&failure, &context),
    }
}

/// A failure to print is not worth a second message; the exit code still tells.
fn report_failure(failure: &Failure, context: &Context) -> ExitCode {
    let _ = context.print_failure(failure);
    ExitCode::from(failure.exit_code())
}
