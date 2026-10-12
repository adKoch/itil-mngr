---
id: TSK-026
title: "Storage: review follow-ups (restore and removal, pack import)"
status: submitted
requirement: REQ-001
release: 0.1
branch: task/TSK-026-storage-review-follow-ups
depends_on: [TSK-021, TSK-022]
scope: [crates/storage/src/removal.rs, crates/storage/src/restore.rs, crates/storage/src/restore/**, crates/storage/src/pack_import.rs, crates/storage/src/lib.rs, crates/storage/tests/trait_removal.rs, crates/storage/tests/trait_restore.rs, crates/storage/tests/import.rs, wiki/pages/storage/persisting.md, wiki/pages/cli/packs.md]
wiki:
rounds: { review: 0/3, defect: 0/3 }
approved_by: owner (chat, 2026-10-11 — M3 plan "ok"; follow-ups within REQ-001)
---
## Must read

## Goal
Trait removal and restore share their logic and stay correct and fast as data grows, and a pack import refuses a
key named twice in one file whatever the database holds (findings from the TSK-022 and TSK-021 reviews; REQ-001 §2.6,
§2.7).

## Acceptance criteria
```gherkin
Scenario: The event order restore relies on is guarded
  Given a trait removal
  Then a test fails if anything is logged between the cleared values and the removal entry

Scenario: Restore stays fast with many records
  Given a trait removed while 5,000 records held its values
  When it is restored
  Then every value comes back, in time that grows in proportion to the records, not their square

Scenario: A key twice in one file is refused
  Given a pack file naming one trait key twice, identical to a trait already stored
  When it is imported
  Then it is refused naming the key, and nothing is written

Scenario: Behaviour is otherwise unchanged
  Then every existing removal, restore and import test passes, and names say what functions do (clean-code rules 6,
    17)
```

## Constraints
- No schema change; storage still writes in one immediate transaction per change.
- Crate roots (`lib.rs`): only this task's own lines (ADR-012).

## Out of scope
- New commands or CLI output changes.

## Testing notes
- Storage integration tests on temporary database files.

## Release notes
- Faster trait restore on large databases; stricter pack import.

## Log
- 2026-10-12 Leader: created from the TSK-022 review (findings 1–3) and the TSK-021 review (findings 1, 3).
