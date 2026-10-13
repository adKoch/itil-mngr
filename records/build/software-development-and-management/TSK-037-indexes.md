---
id: TSK-037
title: "Indexes on request"
status: submitted
requirement: REQ-002
release: 0.2
branch: task/TSK-037-indexes
depends_on: [TSK-032]
scope: [crates/storage/src/indexes.rs, crates/storage/src/indexes/**, crates/storage/src/lib.rs, crates/storage/tests/indexes*.rs, crates/cli/src/commands/indexes/**, crates/cli/tests/indexes*.rs, wiki/pages/storage/indexes.md, wiki/pages/storage/README.md, wiki/pages/cli/indexes.md, wiki/pages/cli/README.md]
wiki:
rounds: { review: 0/3, defect: 0/3 }
approved_by: owner (chat, 2026-10-13 — REQ-002 "approved")
---
## Must read

## Goal
Any field — also of a custom trait — can be indexed on request, so queries on it stay fast as records grow (REQ-002 §2.3).

## Acceptance criteria
```gherkin
Scenario: An index is added
  When `itil index add configuration_item` runs
  Then `itil index list` shows it, it is kept after reopening, and a query on that field uses it

Scenario: Unknown or repeated
  When the field is unknown or already indexed
  Then it is refused naming it

Scenario: Removed
  When `itil index remove configuration_item` runs
  Then it is gone; queries still work

Scenario: Built-ins are indexed
  Then the built-in traits' columns are indexed without a command and listed as such
```

## Constraints
- Index names and SQL come from the field name only after the kernel knows the field; no text from input in SQL
  without a check. `cli.rs`/`commands.rs`: add their own lines to scope when needed (ADR-012).
- Crate roots (`lib.rs`): only this task's own lines (ADR-012). Stored data refuses unknown keys and reads back
  what was written (ADR-011). Tests use temporary database files, never the default one.

## Out of scope
- Indexes on several fields at once.

## Testing notes
- Storage tests (query plan), binary tests.

## Release notes
- `itil index add|list|remove` keep chosen fields fast.

## Log
- 2026-10-13 Leader: created from REQ-002 (v0.2 plan).
