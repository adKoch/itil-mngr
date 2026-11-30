---
covers: [scripts/check.sh, scripts/lib/groups.sh, docs/checks.md]
reviewed: 2026-11-30
---
# Testing

## Layers
- Unit (`tests.rs` child modules next to the code, ADR-008): The kernel's rules and each crate's own logic
- Storage (`crates/storage/tests/`): Real database files in temporary folders,
  including several threads and processes
- Binary (`crates/cli/tests/`): The built `itil` binary run as a process (`assert_cmd`)
- Importer (`importers/*/tests/`): The importer and the built `itil` as processes, on temporary databases, with
  sample records in the importer's folder (`../importers/README.md`)
- Acceptance (`crates/acceptance/tests/`): The tester's black-box tests of each milestone's scenarios, through the
  public interfaces of `kernel` and `storage` (`kernel_*.rs`, `storage_*.rs`) and, from M2, the `itil` binary
  (`cli_*.rs`); temporary database files only

Tests never touch the default database path; they build an `Environment` or pass a path (`../storage/README.md`).

## Check groups
`scripts/check.sh` runs every group; `--group <name>` runs one (`docs/checks.md`).

- `lint`: `check_kernel_dependencies.py`, `check_file_size.py` (300-line ceiling), `check_function_length.py`
  and its tests (`../development/rust.md`), the release-notes tests (`../development/releasing.md`),
  `cargo fmt --check`,
  clippy with warnings as errors (the workspace, then each importer), ruff over `scripts/`, shellcheck
- `test`: `cargo test --workspace`, then each importer's tests with `ITIL_BIN` set to the `itil` the workspace
  tests built (`../importers/README.md`)
- `wiki`: `scripts/lib/check_wiki.py`

- **Rule (ADR-008):** every group finishes within 300 s; `scripts/check.sh` stops a group that runs longer.
- A group runs with `set -e`, so it stops at its first failing command. `cargo ... --locked` fails as soon as
  `Cargo.lock` is stale, and hides every command after it; a check that must name its cause (the kernel dependency
  check) therefore runs before the `--locked` steps.

## What to test
- Test the risky logic: validation, trait and type changes, removals and their effect on records, command edge cases.
- Skip trivial code. One concept per test; test names are sentences.

## Items
| Item | What it covers |
|---|---|
| `acceptance.md` | The tester's black-box tests: helpers, building the binary, schema-2 databases, the 0.1 layers |
| `acceptance-0-2.md` | The 0.2 acceptance tests: pack database, the 0.1 fixture, 20,000-record rows |
| `acceptance-0-3.md` | The 0.3 acceptance tests: windows, typed times, the pack; `ITIL_NOW`, `TZ` |
| `timing-and-load.md` | Concurrency, timing and load tests: loops, ratios, fastest of a few runs |
| `old-databases.md` | Testing on a database an earlier release made: fixtures, a build at the old tag |
