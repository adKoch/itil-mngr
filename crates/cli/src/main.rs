//! The `itil` binary: parses the command line and calls the kernel and storage (ADR-009).

use clap::Parser;

/// A lightweight, local ITSM tool built on a trait-based metamodel.
#[derive(Parser)]
#[command(name = "itil", version)]
struct Cli {}

fn main() {
    Cli::parse();
}
