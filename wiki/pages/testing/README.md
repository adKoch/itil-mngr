---
covers: [crates/**/tests.rs, crates/**/tests/**, importers/*/tests/**, scripts/check.sh, scripts/lib/groups.sh]
reviewed: 2026-10-11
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

- `lint`: `check_kernel_dependencies.py`, `check_file_size.py` (300-line ceiling), `cargo fmt --check`,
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

## Concurrency tests
A test with threads or processes can pass once and still be flaky: a thread test of the storage failed 25 of 30
runs on its own while the check group passed. Before trusting one, run it in a loop, for example
`for i in $(seq 30); do cargo test -q -p storage --test <file> <name> || break; done`, and keep it inside the budget.

## Timing tests
A test of how time grows compares two sizes, not a time against a fixed limit. Debug builds under the full check are
noisy: a 6-times bound where linear growth gives 5 failed about 1 run in 30. Leave twice the expected ratio, take the
fastest of a few runs and let the sizes take turns (`crates/storage/tests/trait_restore.rs`, TSK-026).

## Acceptance tests through the binary (M2 onwards)
- `crates/acceptance/tests/cli_support/` runs `itil` with `HOME` in a temporary folder and `--db` on a file of its own.
  `Command::cargo_bin` finds the binary only if `cli` is built: run `cargo test --workspace` (as `scripts/test.sh`
  does), or `cargo build -p cli` before `cargo test -p acceptance`.
- A file the binary creates gets the ITIL pack. So that tests keep their own traits and types, `Itil::run` first runs
  `db init --empty` when no file is there and the command is not a `db` one, and the binary tests' `Sandbox::new()`
  holds an empty `itil.db` (made with `storage::Database::open`). Pack tests use a file of another name.
- A schema-2 database is built by running `0001_initial.sql` and `0002_text_record_ids.sql` through `rusqlite` and
  setting `user_version` to 2; the binary then migrates it on first use.

## Acceptance tests of M3
- `crates/acceptance/tests/m3_support/` runs `itil` on a database that the test creates itself (`db init`, with or
  without `--empty`), so pack tests see the ITIL pack; the M2 `cli_support` always starts empty.
- `importer_markdown.rs` builds the importer once (`cargo build --manifest-path importers/markdown-records/Cargo.toml`,
  cold about 12 s) and runs it as a process on generated Markdown files. The importer is no workspace member.
- A lint-ceiling check is tried on a copy of the repository: `git ls-files | cpio`-style copy, `git init && git add -A`
  (the flake needs tracked files), add a 301-line `.rs` file, `scripts/check.sh --group lint` fails naming it.

## M3 acceptance tests
- `m3_support/` starts `itil` on a database the test makes itself, so pack tests see the ITIL pack.
- `importer_markdown.rs` builds the importer (no workspace member, cold about 12 s) and runs it on generated files.
- Lint ceiling: copy the repository, `git init && git add -A`, add a 301-line `.rs` file, run the lint group.
