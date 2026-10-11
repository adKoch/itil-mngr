---
covers: [crates/**/tests.rs, crates/**/tests/**, scripts/check.sh, scripts/lib/groups.sh]
reviewed: 2026-10-11
---
# Testing

## Layers
| Layer | Where | What it checks |
|---|---|---|
| Unit | `tests.rs` child modules next to the code (ADR-008) | The kernel's rules and each crate's own logic |
| Storage | `crates/storage/tests/` | Real database files in temporary folders, including several threads and processes |
| Binary | `crates/cli/tests/` | The built `itil` binary run as a process (`assert_cmd`) |
| Acceptance | `crates/acceptance/tests/` | The tester's black-box tests of each milestone's scenarios, through the public interfaces of `kernel` and `storage` until the CLI has commands; temporary database files only |

Tests never touch the default database path; they build an `Environment` or pass a path (`../storage/README.md`).

## Check groups
`scripts/check.sh` runs every group; `--group <name>` runs one (`docs/checks.md`).

| Group | Runs |
|---|---|
| `lint` | `check_kernel_dependencies.py`, `cargo fmt --check`, clippy with warnings as errors, ruff over `scripts/`, shellcheck |
| `test` | `cargo test --workspace` |
| `wiki` | `scripts/lib/check_wiki.py` |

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
