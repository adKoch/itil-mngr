---
id: TSK-005
title: "Kernel: types, records and workflows"
status: submitted
requirement: REQ-001
release: 0.1
branch: task/TSK-005-types-and-records
depends_on: [TSK-003]
scope: [crates/kernel/**, Cargo.toml, Cargo.lock, wiki/pages/metamodel/**, wiki/pages/glossary/metamodel.md]
wiki:
  - wiki/pages/architecture/README.md   # the kernel stays free of IO; events are how reactions travel
  - wiki/pages/testing/README.md   # what to test and how
rounds: { review: 0/3 }
approved_by: owner (chat, 2026-10-11 — "All sound good, proceed")
---
## Must read
[worker, reviewer]
- wiki/pages/metamodel/README.md   # types, the base record, required_on and key rules (ADR-004, ADR-006)
- wiki/pages/glossary/metamodel.md   # terms to keep true: type, prefix, key, event

## Goal
The kernel composes types from traits and own fields, and validates records against their type: fields, workflow
transitions and `required_on` rules, with the key derived from the type's prefix and the record's number (ADR-004).

## Acceptance criteria
```gherkin
Scenario: A type is composed of traits and own fields
  Given the traits "assignable" and "planned_window" in the library
  When the type "change" (prefix CHG) is created with both traits and an own enum field "change_type"
  Then the type's fields are those of both traits plus "change_type"
  And creating it with a trait not in the library, or an own field whose name is taken, is refused

Scenario: A record is validated against its type
  Given the type "change"
  When a record of it gets "planned_start" after "planned_end", and a field no trait of "change" has
  Then validation reports both problems

Scenario: Workflow transitions
  Given the workflow new → assess → authorize → scheduled of "change"
  When a record in "new" is moved to "scheduled"
  Then it is refused as a transition the workflow does not allow

Scenario: Required on a state
  Given "change" requires "backout_plan" on "authorize"
  When a record without "backout_plan" is moved from "assess" to "authorize"
  Then it is refused, naming "backout_plan"

Scenario: The key comes from the type
  Given a record of "change" with number 12
  Then its key is "CHG-12"
```

## Constraints
- Kernel only (no IO). Base record fields as ADR-004: id, type, number, title, description, state, created_at,
  updated_at, tags; times are given to the kernel, never read from a clock.
- A type is (de)serialisable. Field checks reuse TSK-002; trait rules reuse TSK-003.
- The record changes the kernel accepts are described as events (created, field changed, moved), so storage can
  append them to the event log (TSK-006).

## Out of scope
- Relations (M2), derived values of base traits (M3 with the pack), storage, CLI.

## Testing notes
- Unit tests in the kernel crate, one per scenario.

## Release notes
- Types built from traits, records checked against them, workflows with required fields per state.

## Log
- 2026-10-11 Leader: created from REQ-001 §2.1, §2.3, §2.4 and ADR-004.
- 2026-10-11 Leader: added while in flight (owner, 2026-10-11, on a marked exception past 30 lines: "no, split it"):
  split `Display for TraitError` (crates/kernel/src/traits/error.rs, 48 lines) under the 30-line ceiling; within
  this task's scope.
