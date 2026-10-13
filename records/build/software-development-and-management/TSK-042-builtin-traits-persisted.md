---
id: TSK-042
title: "Storage: built-in modes, values and the 0.2 migration"
status: completed
requirement: REQ-002
release: 0.2
branch: task/TSK-042-builtin-traits-persisted
depends_on: [TSK-032]
scope: [crates/storage/tests/trait_restore.rs, crates/storage/src/migrations.rs, crates/storage/src/migrations/0005_*.sql, crates/storage/src/builtin.rs, crates/storage/src/builtin/**, crates/storage/src/record_table.rs, crates/storage/src/record_changes.rs, crates/storage/src/lib.rs, crates/storage/tests/builtin*.rs, crates/cli/tests/database_options.rs, wiki/pages/storage/**]
wiki:
  - wiki/pages/storage/persisting/removal.md   # one transaction that changes columns and logs, as the value moves will
  - wiki/pages/storage/persisting/README.md   # each Database method, one immediate transaction
  - wiki/pages/metamodel/record-edits.md   # the events TSK-032 adds to the record change
  - wiki/pages/testing/README.md   # temporary database files; a 0.1-shaped database in storage tests
  - wiki/pages/architecture/README.md   # storage never validates; the kernel decides
rounds: { review: 1/3, defect: 0/3 }
approved_by: owner (chat, 2026-10-13 — REQ-002 "approved")
---
## Must read
[worker, reviewer]
- wiki/pages/storage/persisting/records.md   # closest model: how records and their events are saved and read back
- wiki/pages/storage/README.md   # migrations and the schema; the version the tests name
- wiki/pages/storage/development.md   # a migration that re-creates a table must drop its indexes first
- wiki/pages/metamodel/types-and-records.md   # the base record that TSK-032 gives the built-in values (its new page builtin-traits.md exists after TSK-032)
[tester]
- wiki/pages/storage/README.md   # opening a file made by 0.1; the schema version
- wiki/pages/cli/README.md   # `db info` shows the schema version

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

Scenario: Record changes are checked against the known lists
  Then every record change is given the stored scopes, users and groups, so the kernel can refuse unknown ones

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
- 2026-10-13 Leader: changed after the librarian's references batch @ 095c2c4 (scope, dependencies or criteria).
- 2026-10-13 Leader: dispatched on its branch @ c768e70 (after TSK-032).
- 2026-10-13 Leader: worker Exception @ ab195e9 — option 1: crates/storage/tests/trait_restore.rs added to scope (name
  the columns in its INSERT … SELECT). The `views` table in 0005 is accepted (TSK-038 keeps views in the database).
- 2026-10-13 Leader: worker submission @ 7c31b5c (on ab195e9 and merge 7b0a024 with TSK-041). Wiki lines (worker):
  Wiki: must-read wiki/pages/storage/persisting/records.md — `record_table::update` writes every column an event can change, so it now also writes the four built-in columns.
  Wiki: must-read wiki/pages/storage/README.md — to add a migration, create `000N_name.sql` and append it to `MIGRATIONS`; the tests take the version from `LATEST_VERSION`.
  Wiki: must-read wiki/pages/storage/development.md — a migration that re-creates a table must drop its indexes first; 0005 only adds columns (ALTER TABLE ADD COLUMN), so it re-creates nothing.
  Wiki: must-read wiki/pages/metamodel/types-and-records.md — the base record; its built-in values are described in builtin-traits.md (from TSK-032), which I used for `Record.builtin` and `with_builtin_rules`.
  Wiki: also used wiki/pages/metamodel/builtin-traits.md, wiki/pages/storage/persisting/README.md, wiki/pages/testing/README.md, wiki/pages/development/reviewing.md
  Wiki: created wiki/pages/storage/builtin.md
  Wiki: updated wiki/pages/storage/README.md, wiki/pages/storage/persisting/README.md, wiki/pages/storage/persisting/records.md, wiki/pages/storage/development.md
- 2026-10-13 Leader: review round 1 — PASS (real v0.1.0 database upgraded to schema 5). Note for TSK-033: cli
  records/change.rs builds `Schema::new` without built-in rules on the unreadable-values path. Wiki lines (reviewer):
  Wiki: must-read wiki/pages/storage/persisting/records.md — `record_table::update` writes every column an event can change. I checked it now also writes the four built-in columns, and that trait removal's update keeps them.
  Wiki: must-read wiki/pages/storage/README.md — the schema version the tests name. The CLI `database_options.rs` test was moved 4 → 5 and `db info` on a real 0.1 file prints 5.
  Wiki: must-read wiki/pages/storage/development.md — a migration that re-creates a table drops its indexes first. 0005 only adds columns and tables, so the rule does not apply. The worker added the matching line for SQL that does not name its columns.
  Wiki: must-read wiki/pages/metamodel/types-and-records.md — built-in values point to `builtin-traits.md`. That page's line "Storage keeps the modes and values (TSK-042)" is now true, so nothing there became untrue.
  Wiki: read wiki/pages/development/reviewing.md, wiki/guidelines.md, wiki/pages/metamodel/builtin-traits.md, wiki/pages/storage/builtin.md
  Wiki: also used agents/reviewer/old-release-database.md, agents/reviewer/merge-wiki-word-limit.md
  Wiki: missing — how to look inside a database file: sqlite3 is not in the dev shell. I added a line on using python3's sqlite3 module to /home/adam/projects/itil-mngr/agents/reviewer/old-release-database.md for the librarian.
- 2026-10-13 Leader: merged into release/0.2; `scripts/check.sh` all groups pass.
