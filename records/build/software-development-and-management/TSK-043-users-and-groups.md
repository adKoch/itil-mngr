---
id: TSK-043
title: "Users and groups, and enforced assignment"
status: submitted
requirement: REQ-002
release: 0.2
branch: task/TSK-043-users-and-groups
depends_on: [TSK-042]
scope: [crates/kernel/src/people.rs, crates/kernel/src/people/**, crates/kernel/src/lib.rs, crates/storage/src/people.rs, crates/storage/src/people/**, crates/storage/src/lib.rs, crates/storage/tests/people*.rs, crates/cli/src/cli.rs, crates/cli/src/commands.rs, crates/cli/src/commands/users/**, crates/cli/src/commands/groups/**, crates/cli/tests/users*.rs, crates/cli/tests/groups*.rs, wiki/pages/cli/setup/directory.md, wiki/pages/cli/setup/README.md, wiki/pages/storage/README.md, wiki/pages/metamodel/builtin-traits.md]
wiki:
rounds: { review: 0/3, defect: 0/3 }
approved_by: owner (chat, 2026-10-13 — REQ-002 "approved")
---
## Must read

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
