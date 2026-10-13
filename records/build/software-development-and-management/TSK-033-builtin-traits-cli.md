---
id: TSK-033
title: "CLI: built-in traits and their values on records"
status: working
requirement: REQ-002
release: 0.2
branch: task/TSK-033-builtin-traits-cli
depends_on: [TSK-030, TSK-042]
scope: [crates/cli/src/commands/db/**, crates/cli/tests/db*.rs, crates/cli/pack/types/*.toml, crates/cli/pack/traits/assignment.toml, crates/acceptance/tests/**, crates/cli/src/cli.rs, crates/cli/src/commands.rs, crates/cli/src/commands/builtin/**, crates/cli/src/commands/records/**, crates/cli/src/pack.rs, crates/cli/src/pack/**, crates/cli/tests/builtin*.rs, crates/cli/tests/records*.rs, crates/cli/tests/pack*.rs, wiki/pages/cli/README.md, wiki/pages/cli/commands.md, wiki/pages/cli/setup/builtin.md, wiki/pages/cli/setup/README.md, wiki/pages/cli/records.md, wiki/pages/cli/pack.md, wiki/pages/metamodel/itil-pack.md]
wiki:
  - wiki/pages/cli/README.md   # global options, db init, errors and exit codes
  - wiki/pages/cli/errors.md   # the messages to refuse a value while a trait is off
  - wiki/pages/storage/README.md   # where the modes and columns of TSK-032 live
  - wiki/pages/architecture/README.md   # the CLI never validates; the kernel decides
  - wiki/pages/testing/acceptance.md   # the 0.1 acceptance tests that a changed pack default may break
rounds: { review: 0/3, defect: 0/3 }
approved_by: owner (chat, 2026-10-13 — REQ-002 "approved")
---
## Must read

[worker, reviewer]
- wiki/pages/cli/records.md   # closest model: `--set` reading, create, set and show, to gain --scope/--assignee/--group/--due
- wiki/pages/cli/commands.md   # laying out a new command group and its binary tests; `cli.rs` and `commands.rs` lines
- wiki/pages/cli/pack.md   # how a new file gets the pack and `db init --empty`: the defaults to change
- wiki/pages/metamodel/itil-pack.md   # the pack's `assignment` trait and the types that use it

[tester]
- wiki/pages/cli/records.md   # what create, set and show print, exit codes and `--json`
- wiki/pages/cli/pack.md   # what `db init` and `db init --empty` create

## Goal
From the command line a database turns built-in traits off, on or enforced, and records get and show their scope, assignee, group and due date (REQ-002 §2.1).

## Acceptance criteria
```gherkin
Scenario: Modes from the command line
  When `itil builtin list` runs, then `itil builtin set assignment on`
  Then the list shows each built-in trait with its mode, and the change is kept

Scenario: Values on records
  Given assignment and due on
  When `itil record create incident --title X --assignee adam --group dba --due 2026-11-01T12:00Z` runs
  Then `record show` and `--json` show them, and `record set --assignee/--group/--due/--scope` changes them, logged

Scenario: Off is refused
  When `--scope` is given while scope is off
  Then exit code 1 naming scope

Scenario: New databases
  When a new database is created with the pack
  Then assignment and due are on and scope is off; `db init --empty` has all three off
```

## Constraints
- Leader decision within REQ-002: new pack databases turn assignment and due on, and the pack types no longer use the
  old `assignment` trait (the built-in replaces it; field names stay unique, ADR-005); scope starts off.
- `cli.rs` and `commands.rs`: only this group's lines.
- Leader decisions: `--set assignee=…`, `--set assignment_group=…` and `--set due=…` keep working as another way to
  set the built-in values, so 0.1 scripts and the importer need no change. Acceptance tests may change only where a
  0.1 fact changed (the pack no longer has the `assignment` trait).
- Crate roots (`lib.rs`): only this task's own lines (ADR-012). Stored data refuses unknown keys and reads back
  what was written (ADR-011). Tests use temporary database files, never the default one.

## Out of scope
- Scopes, users, groups as data (TSK-034); moving 0.1 assignment values (TSK-035).

## Testing notes
- Binary tests on temporary files.

## Release notes
- `itil builtin` and `--scope/--assignee/--group/--due` on records.

## Log
- 2026-10-13 Leader: created from REQ-002 (v0.2 plan).
- 2026-10-13 Leader: changed after the librarian's references batch @ 095c2c4 (scope, dependencies or criteria).
- 2026-10-13 Leader: dispatched (wave 3) after TSK-042.
