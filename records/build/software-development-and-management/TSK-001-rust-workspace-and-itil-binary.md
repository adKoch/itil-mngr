---
id: TSK-001
title: Rust workspace, itil binary, flake package, cargo checks
status: completed
requirement: REQ-001
release: 0.1
branch: task/TSK-001-rust-workspace
depends_on: []
scope: [records/build/software-development-and-management/TSK-001-rust-workspace-and-itil-binary.md, Cargo.toml, Cargo.lock, crates/**, flake.nix, flake.lock, pyproject.toml, .gitignore, scripts/**, src/**, tests/**, docs/**, README.md, wiki/pages/architecture/**, wiki/pages/development/**, wiki/pages/testing/**]
wiki:
  - wiki/pages/development/README.md   # folder index to update when python.md is renamed
  - wiki/pages/development/wiki.md   # rules for updating wiki pages and the Wiki: report lines
rounds: { review: 1/3 }
approved_by: owner (chat, 2026-10-11 — "All sound good, proceed")
---
## Must read
[worker, reviewer]
- wiki/pages/development/rust.md   # toolchain and layout rules this task turns into the Rust page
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
- 2026-10-11 Leader: worker submission @ 0f7d409. Wiki lines (worker):
  Wiki: must-read wiki/pages/development/python.md — toolchain rules (Nix-only tools, new dependency needs owner approval) and layout, carried into development/rust.md
  Wiki: must-read wiki/pages/architecture/README.md — the inward dependency rule, now enforced for the kernel by the lint group
  Wiki: must-read wiki/pages/testing/README.md — the lint/test/wiki groups and the 300 s budget, updated for cargo
  Wiki: read wiki/pages/development/README.md, wiki/pages/development/wiki.md, wiki/pages/metamodel/README.md (not opened), ADR-009
  Wiki: updated wiki/pages/architecture/README.md, wiki/pages/testing/README.md, wiki/pages/development/README.md
  Wiki: created wiki/pages/development/rust.md (renamed from python.md)
  Wiki: missing wiki/pages/README.md and wiki/guidelines.md still mention development/python.md (outside task scope)
- 2026-10-11 Leader: review round 1 — CHANGES REQUESTED: (blocking) kernel check ran after `--locked` clippy, so the
  lint group never named the dependency; (blocking) rust.md/testing README put unit tests inline against clean-code
  rule 11. Wiki lines (reviewer):
  Wiki: must-read wiki/pages/development/rust.md — crates only from ADR-009's list, versions in `[workspace.dependencies]`; also its test-layout line, which conflicts with rule 11 (item 2)
  Wiki: must-read wiki/pages/architecture/README.md — the kernel depends on no other workspace crate, nor on rusqlite or clap, and the lint group enforces it (item 1 checks that enforcement)
  Wiki: must-read wiki/pages/testing/README.md — every group must finish within 300 s; all three passed in about 3 s
  Wiki: read records/design/architecture-management/ADR-009-rust-sqlite-cli-local-first.md (approved crates), .claude/rules/clean-code.md, wiki/pages/development/README.md
  Wiki: missing nothing in the wiki says the order of commands inside a check group matters under `set -e` and `--locked`; note for the librarian at /home/adam/projects/itil-mngr/agents/reviewer/check-groups-locked-order.md
- 2026-10-11 Leader: worker resubmission @ 214fd59 (both blocking fixed). Wiki lines (worker):
  Wiki: updated wiki/pages/development/rust.md, wiki/pages/testing/README.md
  Wiki: also used .claude/rules/clean-code.md rule 11 (unit-test module placement)
- 2026-10-11 Leader: review round 2 — PASS. Wiki lines (reviewer):
  Wiki: must-read wiki/pages/development/rust.md — unit tests live in `<module>/tests.rs`, never inline (ADR-008); I checked that the page now says this
  Wiki: must-read wiki/pages/architecture/README.md — the kernel depends on no other workspace crate, nor on rusqlite or clap; the lint group now names any such dependency
  Wiki: must-read wiki/pages/testing/README.md — every group finishes within 300 s; all three passed in seconds
  Wiki: also used .claude/rules/clean-code.md rule 11; ADR-009 approved-crate list (from round 1)
- 2026-10-11 Leader: merged into release/0.1 @ d5c9f24. Non-blocking for the librarian: rust.md line reflow;
  testing README `covers:` to narrow once a tests.rs exists; python.md still named in wiki/pages/README.md and
  wiki/guidelines.md.
