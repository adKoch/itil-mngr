---
id: TSK-043
title: "Users and groups, and enforced assignment"
status: completed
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
rounds: { review: 1/3, defect: 0/3 }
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
- 2026-10-13 Leader: worker submission @ 818a387 (on ecc9c5d, merged with release/0.2 incl. TSK-034). Group
  membership in the group's JSON. Wiki lines (worker):
  Wiki: must-read wiki/pages/cli/traits.md — add/list/show print the item as `show` does, `--json` is the item as stored, and refusals exit with code 1 naming the key
  Wiki: must-read wiki/pages/storage/persisting/README.md — one immediate transaction per change with its schema event; a kernel refusal needs its own error type because `Database::write` bodies fail only with StorageError
  Wiki: must-read wiki/pages/metamodel/record-edits.md — `RecordEdit::Builtin` edits are checked once against the schema's rules, and all problems are listed
  Wiki: must-read wiki/pages/cli/commands.md — group in `commands/<group>/mod.rs` with `Args` + `run`, one variant line in `cli.rs`, binary tests use `Sandbox` with `--db`
  Wiki: also used wiki/pages/storage/builtin.md, wiki/pages/metamodel/builtin-traits.md, wiki/guidelines.md (folder item and word limits)
  Wiki: created wiki/pages/cli/setup/directory.md, wiki/pages/cli/setup/README.md (both merged with TSK-034's versions)
  Wiki: updated wiki/pages/storage/README.md, wiki/pages/metamodel/builtin-traits.md, wiki/pages/cli/README.md (outside scope, ADR-012), wiki/pages/metamodel/types-and-records.md (outside scope, ADR-012: stale link to the moved cli/types.md)
- 2026-10-13 Leader: review round 1 — PASS. Non-blocking wiki lists (cli/commands.md groups, storage/persisting
  README, cli/errors.md) → librarian batch. Wiki lines (reviewer):
  Wiki: must-read wiki/pages/cli/traits.md — `show` and `add` print the same thing, `--json` is "the item as stored", and a refusal exits with code 1 and one line naming the item. `group add` and `group add-member` follow this.
  Wiki: must-read wiki/pages/storage/persisting/README.md — every change goes with its event in one immediate transaction, and its own transaction (like `load_pack`) when the error is not a `StorageError`. `change_people` follows this.
  Wiki: must-read wiki/pages/metamodel/record-edits.md — `change_record` checks the record once and lists every problem. The enforced-assignment storage test expects both "adma" and "dbx" in one refusal.
  Wiki: must-read wiki/pages/cli/commands.md — a group gets its own `use` line in `cli.rs` and binary tests in `crates/cli/tests/<group>*.rs`. Both are followed, but its Layout list of groups is left short (item 1).
  Wiki: read wiki/pages/development/reviewing.md, wiki/pages/cli/errors.md, wiki/pages/cli/setup/directory.md, wiki/pages/metamodel/builtin-traits.md, wiki/pages/storage/README.md
  Wiki: missing — nothing tells a task adding a command group or storage area to update the group lists in cli/commands.md, storage/persisting/README.md and cli/errors.md.
- 2026-10-13 Leader: merged into release/0.2; `scripts/check.sh` all groups pass.
