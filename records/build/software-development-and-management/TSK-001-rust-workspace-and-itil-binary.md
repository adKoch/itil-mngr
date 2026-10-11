---
id: TSK-001
title: Rust workspace, itil binary, flake package, cargo checks
status: submitted
requirement: REQ-001
release: 0.1
branch: task/TSK-001-rust-workspace
depends_on: []
scope: [records/build/software-development-and-management/TSK-001-rust-workspace-and-itil-binary.md, Cargo.toml, Cargo.lock, crates/**, flake.nix, flake.lock, pyproject.toml, .gitignore, scripts/**, src/**, tests/**, docs/**, README.md, wiki/pages/architecture/**, wiki/pages/development/**, wiki/pages/testing/**]
wiki:
  - wiki/pages/development/README.md   # folder index to update when python.md is renamed
  - wiki/pages/development/wiki.md   # rules for updating wiki pages and the Wiki: report lines
rounds: { review: 0/3 }
approved_by: owner (chat, 2026-10-11 — "All sound good, proceed")
---
## Must read
[worker, reviewer]
- wiki/pages/development/python.md   # toolchain and layout rules this task turns into the Rust page
- wiki/pages/architecture/README.md   # the hexagon and the dependency rule the workspace must keep
- wiki/pages/testing/README.md   # check groups and budgets this task changes

## Goal
Replace the Python/FastAPI skeleton with the Rust workspace of ADR-009, so that every later task builds on crates
`kernel`, `storage` and `cli`, an `itil` binary that the flake can install, and check groups that run cargo.

## Acceptance criteria
```gherkin
Scenario: The checks run on Rust
  Given a clone of the repository and Nix with flakes
  When the owner runs scripts/check.sh
  Then the lint group runs rustfmt, clippy with warnings as errors, ruff over scripts/ and shellcheck
  And the test group runs the workspace's tests
  And every group passes within its 300 s budget

Scenario: The flake installs itil
  Given the flake
  When the owner runs nix build
  Then result/bin/itil --version prints "itil" and the workspace version

Scenario: The kernel stays free of adapters
  Given the workspace
  When kernel declares a dependency on storage, cli, rusqlite or clap
  Then a check group fails and names the dependency

Scenario: Nothing of the Python application is left
  Given the repository after the change
  Then there is no FastAPI app, Python test, run-server or Postgres script, and no Python package in the dev shell
    beyond what scripts/ needs
  And docs/ and the wiki pages of architecture, development and testing describe the Rust workspace
```

## Constraints
- Crates only from ADR-009's approved list; add only those this task needs.
- `kernel` depends on no other workspace crate (ADR-009); `cli` builds the binary named `itil`.
- Python remains only for `scripts/` (the wiki check); its lint config may move out of `pyproject.toml`.
- The `wiki` check keeps passing; `wiki/pages/development/python.md` becomes a Rust page (rename in the README).
  Update that path in this item's Must read too (the only edit allowed in this record; librarian flag).

## Out of scope
- Any command beyond `--version` and `--help`; any SQLite code; selective test runs.

## Testing notes
- `scripts/check.sh` from a plain shell (it re-enters the dev shell); `nix build && ./result/bin/itil --version`.
- To see the dependency check fail: add `clap` to `crates/kernel/Cargo.toml` temporarily and run the lint group.

## Release notes
- The tool is now a Rust workspace with an installable `itil` binary.

## Log
- 2026-10-11 Leader: created from REQ-001 §2.10 and ADR-009.
- 2026-10-11 Leader: librarian references batch @ 96d44c6. Flag: the task renames development/python.md, which its own
  Must read names → the worker may update that one path in this item (added to scope).
