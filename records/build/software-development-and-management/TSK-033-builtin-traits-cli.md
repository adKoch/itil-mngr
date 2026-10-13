---
id: TSK-033
title: "CLI: built-in traits and their values on records"
status: submitted
requirement: REQ-002
release: 0.2
branch: task/TSK-033-builtin-traits-cli
depends_on: [TSK-032]
scope: [crates/cli/src/cli.rs, crates/cli/src/commands.rs, crates/cli/src/commands/builtin/**, crates/cli/src/commands/records/**, crates/cli/src/pack.rs, crates/cli/src/pack/**, crates/cli/tests/builtin*.rs, crates/cli/tests/records*.rs, crates/cli/tests/pack*.rs, wiki/pages/cli/README.md, wiki/pages/cli/builtin.md, wiki/pages/cli/records.md, wiki/pages/cli/pack.md, wiki/pages/metamodel/itil-pack.md]
wiki:
rounds: { review: 0/3, defect: 0/3 }
approved_by: owner (chat, 2026-10-13 — REQ-002 "approved")
---
## Must read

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
- Leader decision within REQ-002: new pack databases turn assignment and due on, so pack types keep an assignee.
- `cli.rs` and `commands.rs`: only this group's lines.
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
