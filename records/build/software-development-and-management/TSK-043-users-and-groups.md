---
id: TSK-043
title: "Users and groups, and enforced assignment"
status: working
requirement: REQ-002
release: 0.2
branch: task/TSK-043-users-and-groups
depends_on: [TSK-042]
scope: [crates/kernel/src/people.rs, crates/kernel/src/people/**, crates/kernel/src/lib.rs, crates/storage/src/people.rs, crates/storage/src/people/**, crates/storage/src/lib.rs, crates/storage/tests/people*.rs, crates/cli/src/cli.rs, crates/cli/src/commands.rs, crates/cli/src/commands/users/**, crates/cli/src/commands/groups/**, crates/cli/tests/users*.rs, crates/cli/tests/groups*.rs, wiki/pages/cli/setup/directory.md, wiki/pages/cli/setup/README.md, wiki/pages/storage/README.md, wiki/pages/metamodel/builtin-traits.md]
wiki:
  - wiki/pages/storage/README.md   # the 0005 tables made by TSK-042; the schema
  - wiki/pages/cli/errors.md   # the messages for a name in use or unknown
  - wiki/pages/metamodel/development.md   # ADR-011: the new events refuse unknown keys and read back
  - wiki/pages/architecture/README.md   # kernel, storage and cli placement
  - wiki/pages/testing/README.md   # temporary database files
rounds: { review: 0/3, defect: 0/3 }
approved_by: owner (chat, 2026-10-13 — REQ-002 "approved")
---
## Must read
[worker, reviewer]
- wiki/pages/cli/traits.md   # closest model: add/list/show of a managed library, its output, JSON and refusals
- wiki/pages/storage/persisting/README.md   # one immediate transaction per change, with its schema event
- wiki/pages/metamodel/record-edits.md   # how a record change is checked; TSK-032 adds the modes and the known-names input (its page builtin-traits.md exists after it)
- wiki/pages/cli/commands.md   # laying out a command group and its binary tests; `cli.rs` and `commands.rs` lines
[tester]
- wiki/pages/cli/traits.md   # output and exit codes of a managed library
- wiki/pages/cli/records.md   # what `record set` prints when a name is refused

## Goal
Users and groups are data the tool manages, and with assignment enforced a record's assignee and group must name known ones (REQ-002 §2.1).

## Acceptance criteria
```gherkin
Scenario: Users and groups
  When `itil user add adam --name "Adam K"`, `itil group add dba` and `itil group add-member dba adam` run
  Then `itil user list` and `itil group show dba` show them, also with --json, kept after reopening

Scenario: Names in use
  When a user or group name is added twice, or an unknown user is added to a group
  Then it is refused naming it

Scenario: Enforced assignment
  Given assignment enforced
  When a record gets assignee "adma" or group "dbx"
  Then it is refused naming the unknown user or group

Scenario: Logged
  Then each addition is a schema event in the log
```

## Constraints
- `cli.rs` and `commands.rs`: only these groups' lines (ADR-012). No passwords or tokens (0.3).
- Crate roots (`lib.rs`): only this task's own lines (ADR-012). Stored data refuses unknown keys and reads back
  what was written (ADR-011). Tests use temporary database files, never the default one.

## Out of scope
- Removing or renaming users or groups.

## Testing notes
- Kernel, storage and binary tests.

## Release notes
- `itil user|group` manage people; enforced assignment checks them.

## Log
- 2026-10-13 Leader: created from REQ-002 (v0.2 plan).
- 2026-10-13 Leader: dispatched (wave 3) after TSK-042.
- 2026-10-13 Leader: worker Exception @ ecc9c5d (cli/ wiki folder at 11 items). Decision: TSK-034 already moved
  cli/types.md into cli/setup/ (in review); TSK-043 merges release/0.2 once TSK-034 is merged and resolves the shared
  setup/README.md and setup/directory.md, then submits. No other move.
