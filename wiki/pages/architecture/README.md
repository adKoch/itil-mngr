---
covers: [Cargo.toml, crates/**, scripts/lib/check_kernel_dependencies.py]
reviewed: 2026-10-11
---
# Architecture

A hexagon: the **kernel** in the middle, **adapters** around it, as one Cargo workspace (ADR-009).

| Part | Crate | What it holds |
|---|---|---|
| Kernel | `crates/kernel` | Base record, traits, types, validation, the event model. No IO: no SQL, no file or clock access of its own |
| Storage adapter | `crates/storage` | SQLite compiled into the binary; records in one table, trait fields as JSON (ADR-009) |
| Command line | `crates/cli` | Builds the `itil` binary; turns arguments into kernel calls and results into output |

Today the crates are empty shells and `itil` answers `--version` and `--help` only.

## Rules
- **Rule (ADR-008):** dependencies point inward: the kernel depends on no other workspace crate, and on neither
  `rusqlite` nor `clap`. The `lint` group runs `scripts/lib/check_kernel_dependencies.py`, which names the
  offending dependency.
- **Rule (ADR-006):** reactions to changes (timestamps aside from base traits, notifications, cascades) go through
  the event log, never into trait definitions.

## Why
The kernel holds the metamodel's rules (`../metamodel/README.md`). Keeping it free of IO lets its unit tests run fast
and lets other adapters (a sync server, an importer of Markdown records) reuse it.
