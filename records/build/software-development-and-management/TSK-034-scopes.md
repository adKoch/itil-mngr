---
id: TSK-034
title: "Scopes as data"
status: submitted
requirement: REQ-002
release: 0.2
branch: task/TSK-034-scopes
depends_on: [TSK-042]
scope: [crates/kernel/src/scopes.rs, crates/kernel/src/scopes/**, crates/kernel/src/lib.rs, crates/storage/src/scopes.rs, crates/storage/src/scopes/**, crates/storage/src/lib.rs, crates/storage/tests/scopes*.rs, crates/cli/src/cli.rs, crates/cli/src/commands.rs, crates/cli/src/commands/scopes/**, crates/cli/tests/scopes*.rs, wiki/pages/cli/setup/directory.md, wiki/pages/cli/setup/README.md, wiki/pages/storage/README.md, wiki/pages/metamodel/builtin-traits.md]
wiki:
rounds: { review: 0/3, defect: 0/3 }
approved_by: owner (chat, 2026-10-13 — REQ-002 "approved")
---
## Must read

## Goal
Scopes are data the tool manages, and a record can only be given a scope that exists (REQ-002 §2.1; enforcement by tokens is 0.3).

## Acceptance criteria
```gherkin
Scenario: Scopes are added and listed
  When `itil scope add checkout --name "Checkout platform"` and `itil scope list` run
  Then checkout is listed, also with --json, and is kept after reopening

Scenario: A key in use
  When a scope key is added twice
  Then it is refused naming it

Scenario: Only known scopes on records
  Given scope on
  When a record is given scope "chekout"
  Then it is refused naming the unknown scope

Scenario: Logged
  Then each added scope is a schema event in the log
```

## Constraints
- `cli.rs` and `commands.rs`: only this group's lines (ADR-012). The `cli/setup/` wiki folder is new: create its
  README if no other task has.
- Crate roots (`lib.rs`): only this task's own lines (ADR-012). Stored data refuses unknown keys and reads back
  what was written (ADR-011). Tests use temporary database files, never the default one.

## Out of scope
- Removing or renaming scopes; enforcement (0.3).

## Testing notes
- Kernel, storage and binary tests.

## Release notes
- `itil scope add|list`.

## Log
- 2026-10-13 Leader: created from REQ-002 (v0.2 plan).
