---
covers: [Cargo.toml, crates/**, scripts/lib/check_kernel_dependencies.py]
reviewed: 2026-10-11
---
# Architecture

A hexagon: the **kernel** in the middle, **adapters** around it, as one Cargo workspace (ADR-009).

| Part | Crate | What it holds |
|---|---|---|
| Kernel | `crates/kernel` | Base record, traits, types, validation, the event model. No IO: no SQL, no file or clock access of its own (`../metamodel/README.md`) |
| Storage adapter | `crates/storage` | SQLite compiled into the binary; records in one table, trait fields as JSON (ADR-009; `../storage/README.md`) |
| Command line | `crates/cli` | Builds the `itil` binary: global options, `itil db info`, the command groups (`../cli/README.md`) |
| Acceptance | `crates/acceptance` | Tests only: the milestone scenarios through the public interfaces (`../testing/README.md`) |

The kernel and storage are built up to persisting traits, types, records and their events; commands that use them
come later.

## Rules
- **Rule (ADR-008):** dependencies point inward: the kernel depends on no other workspace crate, and on neither
  `rusqlite` nor `clap`. The `lint` group runs `scripts/lib/check_kernel_dependencies.py`, which names the
  offending dependency.
- **Rule (ADR-006):** reactions to changes (timestamps aside from base traits, notifications, cascades) go through
  the event log, never into trait definitions.

## Why
The kernel holds the metamodel's rules. Keeping it free of IO lets its unit tests run fast and lets other adapters
(a sync server, an importer of Markdown records) reuse it.

## Keeping IO out in practice
A dependency's default features can bring IO-capable code in (`jiff`'s defaults read the system time zone and
zoneinfo files). The workspace declares `jiff` with `default-features = false, features = ["std"]`; `cargo tree -p
kernel -e features -i <crate>` shows what a dependency turns on. The rule is in `../development/rust.md` (ADR-011).
