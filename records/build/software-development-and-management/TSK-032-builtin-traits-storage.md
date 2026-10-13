---
id: TSK-032
title: "Kernel and storage: built-in traits with modes"
status: submitted
requirement: REQ-002
release: 0.2
branch: task/TSK-032-builtin-traits-storage
depends_on: []
scope: [crates/kernel/src/builtin.rs, crates/kernel/src/builtin/**, crates/kernel/src/records.rs, crates/kernel/src/records/**, crates/kernel/src/lib.rs, crates/storage/src/migrations.rs, crates/storage/src/migrations/0005_*.sql, crates/storage/src/builtin*.rs, crates/storage/src/builtin/**, crates/storage/src/record_table.rs, crates/storage/src/record_changes.rs, crates/storage/src/lib.rs, crates/storage/tests/builtin*.rs, crates/cli/tests/database_options.rs, wiki/pages/metamodel/builtin-traits.md, wiki/pages/metamodel/README.md, wiki/pages/storage/**]
wiki:
  - wiki/pages/storage/development.md   # migrations that re-create a table must drop its indexes first
  - wiki/pages/metamodel/types-and-records.md   # the Record, the events and the title rules this task builds on
  - wiki/pages/metamodel/fields-and-traits.md   # field names are unique; reserved base names
  - wiki/pages/architecture/README.md   # kernel stays free of IO, storage holds SQL
  - wiki/pages/testing/README.md   # tests on temporary files, never the default database
rounds: { review: 0/3, defect: 0/3 }
approved_by: owner (chat, 2026-10-13 — REQ-002 "approved")
---
## Must read

[worker, reviewer]
- wiki/pages/storage/persisting/records.md   # closest model: columns, events and the change saved in one transaction
- wiki/pages/storage/README.md   # migrations (the 0005 file), the schema, `new_record_id()` for ids a migration invents
- wiki/pages/metamodel/record-edits.md   # `change_record`: edits, events, no event for a no-op
- wiki/pages/metamodel/development.md   # ADR-011: unknown keys refused, write/read symmetry for new events and settings

[tester]
- wiki/pages/storage/README.md   # opening and migrating a 0.1-shaped file; the schema
- wiki/pages/cli/records.md   # `record show` and the history that shows a logged change

## Goal
A database can turn the built-in traits scope, assignment and due off, on or enforced; when on, every record can carry their values in indexed columns, checked by the kernel and logged like any change (REQ-002 §2.1).

## Acceptance criteria
```gherkin
Scenario: Built-in traits start off
  Given a database made by 0.1, migrated
  Then scope, assignment and due are off and every record reads as before

Scenario: A built-in trait is turned on
  When assignment is turned on
  Then any record of any type can be given an assignee and a group, they are stored in their own indexed columns,
    and the change is logged in the record's history

Scenario: Off means refused
  When a record is given a scope while scope is off
  Then it is refused naming scope

Scenario: Modes are logged and kept
  When a mode changes
  Then it is logged as a schema change and reads back after the database is reopened
```

## Constraints
- Built-in traits apply to every record of every type when on; their logic is code, not data (ADR-006)
  (Leader decision within REQ-002).
- One numbered migration (0005) adds every column and table 0.2 needs for scope, assignment, due, scopes, users
  and groups, so later tasks add no migration of their own.
- Crate roots (`lib.rs`): only this task's own lines (ADR-012). Stored data refuses unknown keys and reads back
  what was written (ADR-011). Tests use temporary database files, never the default one.

## Out of scope
- CLI commands (TSK-033); scopes, users and groups as data and the enforced checks (TSK-034); moving 0.1's
  assignment trait values (TSK-035).

## Testing notes
- Kernel unit tests; storage integration tests including a 0.1-shaped database.

## Release notes
- Built-in traits: scope, assignment and due, each off, on or enforced.

## Log
- 2026-10-13 Leader: created from REQ-002 (v0.2 plan).
