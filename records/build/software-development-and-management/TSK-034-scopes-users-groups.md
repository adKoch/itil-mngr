---
id: TSK-034
title: "Scopes, users and groups as data, and enforced checks"
status: submitted
requirement: REQ-002
release: 0.2
branch: task/TSK-034-scopes-users-groups
depends_on: [TSK-032]
scope: [crates/kernel/src/builtin/**, crates/kernel/src/directory.rs, crates/kernel/src/directory/**, crates/kernel/src/lib.rs, crates/storage/src/directory.rs, crates/storage/src/directory/**, crates/storage/src/builtin*.rs, crates/storage/src/lib.rs, crates/storage/tests/directory*.rs, crates/cli/src/commands/scopes/**, crates/cli/src/commands/users/**, crates/cli/src/commands/groups/**, crates/cli/tests/scopes*.rs, crates/cli/tests/users*.rs, wiki/pages/metamodel/builtin-traits.md, wiki/pages/cli/directory.md, wiki/pages/cli/README.md]
wiki:
  - wiki/pages/storage/README.md   # opening, migrations, the schema 0005 adds
  - wiki/pages/metamodel/fields-and-traits.md   # unique names, the kernel's checks of a field
  - wiki/pages/architecture/README.md   # kernel, storage and cli placement for code in all three
  - wiki/pages/cli/README.md   # the group registers in the command list; errors and exit codes
  - wiki/pages/cli/links.md   # a small group on records, with add/remove/list output
rounds: { review: 0/3, defect: 0/3 }
approved_by: owner (chat, 2026-10-13 — REQ-002 "approved")
---
## Must read

[worker, reviewer]
- wiki/pages/cli/traits.md   # closest model: a library managed as data from the CLI (add, list, show) and its output
- wiki/pages/storage/persisting/records.md   # a change and its event saved in one transaction
- wiki/pages/cli/commands.md   # laying out a command group and its tests; `cli.rs` and `commands.rs`
- wiki/pages/metamodel/development.md   # ADR-011: unknown keys refused, write/read symmetry for stored directory data

[tester]
- wiki/pages/cli/traits.md   # list/show/add output, `--json` and exit codes of a managed library
- wiki/pages/cli/errors.md   # the refusals the commands print

## Goal
Scopes, users and groups are data the tool manages, and when a built-in trait is enforced its values must name known ones (REQ-002 §2.1; scope enforcement by tokens is 0.3).

## Acceptance criteria
```gherkin
Scenario: Scopes are managed
  When `itil scope add checkout --name "Checkout platform"` and `itil scope list` run
  Then the scope is listed; a record can be given scope checkout only if it exists

Scenario: Users and groups
  When `itil user add adam --name "Adam K"`, `itil group add dba` and `itil group add-member dba adam` run
  Then `itil user list` and `itil group show dba` show them

Scenario: Enforced assignment
  Given assignment enforced
  When a record gets assignee "adma" or group "dbx"
  Then it is refused naming the unknown user or group; with assignment on (not enforced) any text is accepted

Scenario: Kept and logged
  Then every addition is logged and reads back after reopening; a key in use is refused
```

## Constraints
- Scope keys and user and group names are unique; removal is out of scope for 0.2.
- The CLI groups register in `cli.rs` and `commands.rs` — add those two files' own lines to this task's scope when
  needed (ADR-012).
- Crate roots (`lib.rs`): only this task's own lines (ADR-012). Stored data refuses unknown keys and reads back
  what was written (ADR-011). Tests use temporary database files, never the default one.

## Out of scope
- Removing or renaming users, groups or scopes; tokens and scope enforcement (0.3).

## Testing notes
- Kernel, storage and binary tests.

## Release notes
- `itil scope|user|group` manage the directory; enforced assignment checks it.

## Log
- 2026-10-13 Leader: created from REQ-002 (v0.2 plan).
