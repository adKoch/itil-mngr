---
id: TSK-009
title: "CLI skeleton: database options, --json, errors and exit codes, itil db info"
status: completed
requirement: REQ-001
release: 0.1
branch: task/TSK-009-cli-skeleton
depends_on: []
scope: [crates/cli/**, wiki/pages/cli/**, wiki/pages/architecture/README.md, wiki/pages/README.md, docs/**, README.md]
wiki:
  - wiki/pages/development/wiki.md   # this task adds wiki/pages/cli/ and its README: how to write and register a page
  - wiki/pages/README.md   # the map this task extends with the cli folder (guidelines: a built adapter has README.md plus a page per subject)
  - wiki/pages/metamodel/development.md   # error enums with checked messages: the shape the CLI's errors should follow
  - wiki/pages/glossary/project.md   # terms of the process and tool
rounds: { review: 1/3, defect: 0/3 }
approved_by: owner (chat, 2026-10-11 — M2 scope "3. ok")
---
## Must read
[worker, reviewer]
- wiki/pages/architecture/README.md   # the cli crate and the dependency rules: clap only in cli, never in the kernel (ADR-008)
- wiki/pages/storage/README.md   # path resolution (--db, ITIL_DB, defaults), Environment, Database::open
- wiki/pages/development/rust.md   # workspace layout, binary tests in crates/cli/tests/ with assert_cmd (ADR-008)
- wiki/pages/testing/README.md   # binary layer, tests never touch the default database path

[tester]
- wiki/pages/testing/README.md   # layers and budgets
- wiki/pages/storage/README.md   # database path order the CLI must follow

## Goal
`itil` gets the shared behaviour every command needs — choosing the database, human or JSON output, clear errors and
exit codes — and one real command, `itil db info`, so the trait, type, record and link commands (TSK-010 … TSK-013)
can be built in parallel on it (REQ-001 §2.8, §2.9).

## Acceptance criteria
```gherkin
Scenario: The database is chosen and opened
  Given no database file at a path P
  When the owner runs `itil --db P db info`
  Then the file is created and migrated, and the output names P and the schema version
  And without --db, ITIL_DB is used, and without both the default path (ADR-009)

Scenario: JSON output
  When `itil --json db info` runs
  Then stdout is one JSON object with the path and the schema version, and nothing else

Scenario: Refusals and their exit code
  Given a command the kernel or storage refuses
  Then the reason is written to stderr, every problem on its own line, and the exit code is 1
  And with --json, stderr holds one JSON object with the error and its list of problems

Scenario: Usage errors
  When an unknown command or option is given
  Then the exit code is 2 and the usage is shown

Scenario: The command groups are there
  When `itil --help` runs
  Then it lists db, trait, type, record and link; the groups not built yet say so and exit with 2
```

## Constraints
- Each command group lives in its own module under `crates/cli/src/commands/<group>/` (traits, types, records,
  links), so TSK-010 … TSK-013 each change only their own module and their own test files
  (`crates/cli/tests/<group>*.rs`). This task creates the modules and their registration.
- The CLI reads the clock and passes times to the kernel; it never validates by itself.
- Tests run the binary against temporary database files (`--db`), never the default path.

## Out of scope
- The trait, type, record and link commands themselves.

## Testing notes
- Binary tests with assert_cmd; check stdout, stderr and the exit code for each scenario.

## Release notes
- `itil` chooses its database, prints JSON on request and reports errors with clear exit codes.

## Log
- 2026-10-11 Leader: created from REQ-001 §2.8, §2.9.
- 2026-10-11 Leader: dispatched; root Cargo.toml and Cargo.lock dependency lines allowed (shared with TSK-007) in case the cli needs an approved crate.
- 2026-10-11 Leader: review round 1 — CHANGES REQUESTED (out-of-scope, over-long, conflicting edit of the
  architecture page). Decisions: architecture README added to scope for the Command line line (the correction is
  needed; merge release/0.1 first); `Failure` gets one general case for a command's own input refusals now, so
  TSK-010 … TSK-013 never edit it in parallel.
- 2026-10-11 Leader: worker submission @ dd39897. Wiki lines (worker):
  Wiki: must-read wiki/pages/architecture/README.md — the cli crate is an adapter, clap stays out of the kernel
  Wiki: must-read wiki/pages/storage/README.md — resolve_database_path(explicit, &Environment) order is --db, ITIL_DB, then the XDG/HOME default; Database::open creates and migrates
  Wiki: must-read wiki/pages/development/rust.md — binary tests go in crates/cli/tests/ using assert_cmd; unit tests go in a tests.rs child module
  Wiki: must-read wiki/pages/testing/README.md — tests never touch the default database path
  Wiki: read wiki/pages/development/wiki.md, wiki/pages/metamodel/development.md, wiki/guidelines.md
  Wiki: created wiki/pages/cli/README.md, wiki/pages/cli/commands.md
  Wiki: updated wiki/pages/README.md, wiki/pages/architecture/README.md
  Wiki: missing nothing
- 2026-10-11 Leader: review round 1 wiki lines (reviewer):
  Wiki: must-read wiki/pages/architecture/README.md — the cli crate is an adapter; clap and IO stay out of the kernel. The cli code keeps to this, but the page's own Command line line is the conflict in item 1.
  Wiki: must-read wiki/pages/storage/README.md — the path order is the explicit path, then ITIL_DB, then the XDG/HOME default, and Database::open creates and migrates. Context::open_database follows this, and I confirmed it by running the binary.
  Wiki: must-read wiki/pages/development/rust.md — binary tests use assert_cmd in crates/cli/tests/, and unit tests sit in a tests.rs child module. failure/tests.rs and tests/*.rs follow this.
  Wiki: must-read wiki/pages/testing/README.md — tests never touch the default database path. The Sandbox sets HOME and unsets ITIL_DB and XDG_DATA_HOME, so they don't.
  Wiki: read wiki/guidelines.md (release/0.1 version, 120-character rule), wiki/pages/cli/README.md, wiki/pages/cli/commands.md, wiki/pages/README.md
  Wiki: missing nothing in the wiki says what to do when a change makes a page outside the task's scope untrue (see the librarian note)
- 2026-10-11 Leader: worker resubmission @ b5bf155. Wiki lines (worker):
  Wiki: must-read wiki/pages/architecture/README.md — the cli crate is an adapter and clap stays out of the kernel
  Wiki: must-read wiki/pages/storage/README.md — path order is --db, then ITIL_DB, then the default
  Wiki: must-read wiki/pages/development/rust.md — binary tests go in crates/cli/tests/ with assert_cmd
  Wiki: must-read wiki/pages/testing/README.md — tests never touch the default database path
  Wiki: updated wiki/pages/architecture/README.md, wiki/pages/cli/README.md, wiki/pages/cli/commands.md
- 2026-10-11 Leader: review round 2 — PASS. Wiki lines (reviewer):
  Wiki: must-read wiki/pages/architecture/README.md — the cli crate is an adapter and clap stays out of the kernel. The Command line item now matches what the crate does.
  Wiki: must-read wiki/pages/storage/README.md — path order is --db, ITIL_DB, then the default, and Database::open creates and migrates. Context::open_database is unchanged and still follows this.
  Wiki: must-read wiki/pages/development/rust.md — binary tests use assert_cmd in crates/cli/tests/, and unit tests sit in tests.rs child modules. The new tests follow this.
  Wiki: must-read wiki/pages/testing/README.md — tests never touch the default database path. The Sandbox still sets HOME and unsets ITIL_DB and XDG_DATA_HOME.
  Wiki: read wiki/pages/cli/README.md, wiki/pages/cli/commands.md, wiki/guidelines.md (120-character rule)
  Wiki: missing the wiki has no convention on whether review fixes may go into a merge commit; it is only the nitpick in item 3.
- 2026-10-11 Leader: merged into release/0.1. Non-blocking left: `database_options()` returns `GlobalOptions`;
  `exit_code` keeps a wildcard arm.
