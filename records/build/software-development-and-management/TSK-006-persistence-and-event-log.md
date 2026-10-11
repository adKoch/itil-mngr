---
id: TSK-006
title: "Storage: traits, types and records persisted with the event log"
status: submitted
requirement: REQ-001
release: 0.1
branch: task/TSK-006-persistence
depends_on: [TSK-004, TSK-005]
scope: [crates/storage/**, crates/kernel/**, Cargo.toml, Cargo.lock, wiki/pages/storage/**, wiki/pages/metamodel/**]
wiki:
  - wiki/pages/glossary/metamodel.md   # terms: event, trait, type
  - wiki/pages/testing/README.md   # what to test and how
rounds: { review: 0/3 }
approved_by: owner (chat, 2026-10-11 — "All sound good, proceed")
---
## Must read
[worker, reviewer]
- wiki/pages/architecture/README.md   # storage adapter and the event-log rule (ADR-006)
- wiki/pages/metamodel/README.md   # trait removal clears fields from records (ADR-005)

## Goal
Traits, types and records survive between `itil` runs, every accepted change is appended to the event log, and a
trait removal clears its fields everywhere while keeping the cleared values in the log (ADR-005, ADR-006).

## Acceptance criteria
```gherkin
Scenario: Traits, types and records are kept
  Given a database where a custom trait, a type using it and a record of that type were saved
  When the database is opened again
  Then the trait, the type and the record read back equal to what was saved, the record with its key

Scenario: Every change is an event
  Given a record that was created, had a field changed and was moved to another state
  When its events are read
  Then there are three, in order, each with its time and what changed (old and new value of the field)

Scenario: A removal's impact counts records
  Given the custom trait "vendor" used by "change", and 3 change records of which 2 hold "vendor_name"
  When its removal is planned
  Then the impact names "change" and 2 records holding values

Scenario: A removal clears fields and keeps their values
  Given that plan
  When the removal is carried out
  Then no record holds "vendor_name", the trait and its use by "change" are gone
  And the event log holds each cleared value with its record, so the removal can be undone later

Scenario: A refused change leaves nothing behind
  Given a record update the kernel refuses
  Then the record and the event log are unchanged
```

## Constraints
- Validation stays in the kernel; storage persists only what the kernel accepted. Each change and its events are
  written in one transaction.
- Trait fields stored as JSON; record numbers from TSK-004.
- Tests use temporary files.
- A removal also takes the removed fields out of the `required_on` rules of the types that used the trait, and
  its impact names those rules (ADR-005: "which workflow rules name its fields"); otherwise records in such a state
  could never move again (TSK-005 review). The kernel side of this is in scope.
- What storage reads back is refused when it has unknown keys: `Transition` and `FieldDefinition` refuse them too, as
  types and workflows already do (TSK-005 review).

## Out of scope
- Undoing a removal (M3), relations (M2), CLI.

## Testing notes
- Integration tests in the storage crate, one per scenario.

## Release notes
- Traits, types and records are saved, every change is logged, and removing a trait keeps the cleared values.

## Log
- 2026-10-11 Leader: created from REQ-001 §2.2, §2.6 and ADR-005, ADR-006.
- 2026-10-11 Leader: kernel and metamodel wiki added to scope; constraint on required_on rules after a removal (TSK-005 review note 7).
