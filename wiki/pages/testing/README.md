---
covers: [crates/**, scripts/check.sh, scripts/lib/groups.sh]
reviewed: 2026-10-11
---
# Testing

## Layers
| Layer | Where | What it checks |
|---|---|---|
| Unit | `tests.rs` child modules next to the code (ADR-008) | The kernel's rules and each crate's own logic |
| Binary | `crates/cli/tests/` | The built `itil` binary run as a process (`assert_cmd`); black-box tests with a real database come with the tester (ADR-007) |
| Acceptance | `crates/acceptance/` (tests only) | The tester's black-box tests of each milestone's scenarios, through the public interfaces of `kernel` and `storage` until the CLI has commands; they use temporary database files only |

## Check groups
`scripts/check.sh` runs every group; `--group <name>` runs one (`docs/checks.md`).

| Group | Runs |
|---|---|
| `lint` | `cargo fmt --check`, clippy with warnings as errors, `check_kernel_dependencies.py` (the kernel keeps off adapters), ruff over `scripts/`, shellcheck |
| `test` | `cargo test --workspace` |
| `wiki` | `scripts/lib/check_wiki.py` |

- **Rule (ADR-008):** every group finishes within 300 s; `scripts/check.sh` stops a group that runs longer.

## What to test
- Test the risky logic: validation, trait and type changes, removals and their effect on records, command edge cases.
- Skip trivial code. One concept per test; test names are sentences.
