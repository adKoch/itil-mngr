---
id: TSK-050
title: "Storage: refuse a write whose window overlaps an open record"
status: working
requirement: REQ-003
release: 0.3
branch: task/TSK-050-exclusive-windows-storage
depends_on: [TSK-049]
scope: [crates/storage/src/record_changes.rs, crates/storage/src/exclusive.rs, crates/storage/src/exclusive/**, crates/storage/src/error.rs, crates/storage/src/lib.rs, crates/storage/tests/exclusive*.rs, wiki/pages/storage/**]
wiki:
  - wiki/pages/storage/README.md   # the immediate write transaction and numbering, which the check shares
  - wiki/pages/storage/query/sql.md   # how storage reads a field path in SQL, for finding the conflicting records in one query
  - wiki/pages/storage/indexes.md   # an index on the key field keeps the conflict query from scanning the type
  - wiki/pages/storage/persisting/README.md   # the list of storage calls and their errors
  - wiki/pages/metamodel/types/type-example.md   # state categories: only new and active records count
rounds: { review: 0/3, defect: 0/3 }
approved_by: owner (chat, 2026-11-18 — REQ-003 "Approved")
---
## Must read
[worker, reviewer]
- wiki/pages/storage/persisting/records.md   # closest model: create, change and move records, several edits as one change in one transaction
- wiki/pages/storage/development.md   # checks on write, opening and writing from several processes, testing concurrency
- wiki/pages/testing/timing-and-load.md   # the two-connection case: loop a concurrency test before trusting it

## Goal
Creating a record, changing its key, start or end field, or moving it back to an open state is refused when its
window overlaps an open record with the same key under an exclusive-window rule; the refusal names every
conflicting record and its window (REQ-003 §2.1).

## Acceptance criteria
```gherkin
Scenario: An overlapping record is refused
  Given an open record for DB-3 from 10:00 to 12:00 under an exclusive rule
  When a record for DB-3 from 11:00 to 13:00 is created
  Then nothing is written, no event is logged, and the error names the first record and its window

Scenario: Moving the window or reopening is checked too
  Given two records for DB-3 that do not overlap, or a cancelled one that would
  When one's end is moved into the other's window, or the cancelled one is moved back to an open state
  Then the change is refused the same way

Scenario: Two writers at the same moment
  Given two connections to one database file
  When both create a record for DB-3 from 10:00 to 12:00 at the same time
  Then exactly one is written and the other is refused as a conflict

Scenario: Rules added later
  Given open records that already overlap when a type gains a trait with the rule
  Then they stay as stored, and only later changes to them are checked
```

## Constraints
- The check and the write are in the same write transaction (ADR-006); no overlap can be written by two processes.
- The error tells a conflict apart from other refusals, so the CLI can give it its own exit code.
- Finding the conflicting records stays one query, not a scan of all records of the type.
- `lib.rs`: only this task's own lines (ADR-012). Tests use temporary database files.

## Out of scope
- The CLI exit code and message (TSK-053). Re-checking stored records when a rule is added.

## Testing notes
- Storage tests on temporary files; the concurrency case with two connections to one file.

## Release notes
- The database refuses records whose exclusive window overlaps an open one.

## Log
- 2026-11-18 Leader: references set by the librarian @ 555ca9e.
- 2026-11-18 Leader: dispatched to the worker (wave 2), branch from release/0.3 @ f4a5bbb.
