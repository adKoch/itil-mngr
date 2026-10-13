---
id: TSK-042
title: "Storage: built-in modes, values and the 0.2 migration"
status: submitted
requirement: REQ-002
release: 0.2
branch: task/TSK-042-builtin-traits-persisted
depends_on: [TSK-032]
scope: [crates/storage/src/migrations.rs, crates/storage/src/migrations/0005_*.sql, crates/storage/src/builtin.rs, crates/storage/src/builtin/**, crates/storage/src/record_table.rs, crates/storage/src/record_changes.rs, crates/storage/src/lib.rs, crates/storage/tests/builtin*.rs, crates/cli/tests/database_options.rs, wiki/pages/storage/**]
wiki:
rounds: { review: 0/3, defect: 0/3 }
approved_by: owner (chat, 2026-10-13 — REQ-002 "approved")
---
## Must read

## Goal
Storage keeps the built-in modes and every record's built-in values in their own indexed columns, so they are kept, logged and fast to filter (REQ-002 §2.1).

## Acceptance criteria
```gherkin
Scenario: A 0.1 database is migrated
  Given a database made by 0.1
  When it is opened
  Then it is migrated to schema 5, all three built-ins are off, and every record reads as before

Scenario: Modes are kept and logged
  When assignment is turned on and due enforced
  Then the modes read back after reopening and each change is a schema event in the log

Scenario: Values are kept in columns
  Given assignment and due on
  When a record gets an assignee, group and due date
  Then they read back after reopening, are logged in the record's history, and sit in indexed columns

Scenario: All the 0.2 tables exist
  Then the migration also creates the tables for scopes, users, groups and settings that later tasks use
```

## Constraints
- One migration (0005) for all of 0.2; later tasks add no migration. One immediate transaction per change.
- Crate roots (`lib.rs`): only this task's own lines (ADR-012). Stored data refuses unknown keys and reads back
  what was written (ADR-011). Tests use temporary database files, never the default one.

## Out of scope
- CLI (TSK-033); scopes, users, groups logic (TSK-034, TSK-043).

## Testing notes
- Storage integration tests including a 0.1-shaped database.

## Release notes
- (with TSK-032) Built-in values are stored in indexed columns.

## Log
- 2026-10-13 Leader: created from REQ-002 (v0.2 plan).
