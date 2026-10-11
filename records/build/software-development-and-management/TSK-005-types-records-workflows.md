---
id: TSK-005
title: "Kernel: types, records and workflows"
status: completed
requirement: REQ-001
release: 0.1
branch: task/TSK-005-types-and-records
depends_on: [TSK-003]
scope: [crates/kernel/**, Cargo.toml, Cargo.lock, wiki/pages/metamodel/**, wiki/pages/glossary/metamodel.md]
wiki:
  - wiki/pages/architecture/README.md   # the kernel stays free of IO; events are how reactions travel
  - wiki/pages/testing/README.md   # what to test and how
rounds: { review: 1/3 }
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
- 2026-10-11 Leader: worker submission @ 17c5e22 (with the in-flight TraitError split). Wiki lines (worker):
  Wiki: must-read wiki/pages/metamodel/README.md — types, base record fields, required_on and key rules (ADR-004, ADR-006) and the Leader's safe-edit/trait-library description
  Wiki: must-read wiki/pages/glossary/metamodel.md — kept terms type, prefix, key, event
  Wiki: read wiki/pages/architecture/README.md (kernel free of IO), wiki/pages/testing/README.md (one concept per test, test child modules)
  Wiki: also used wiki/guidelines.md (600-word page limit led to the page split)
  Wiki: created wiki/pages/metamodel/types-and-records.md
  Wiki: updated wiki/pages/metamodel/README.md, wiki/pages/glossary/metamodel.md (workflow, required_on)
- 2026-10-11 Leader: review round 1 — CHANGES REQUESTED: (blocking) the wiki's type example did not match the serde
  form and unknown keys were silently dropped; (blocking) flag argument in a test builder. Wiki lines (reviewer):
  Wiki: must-read wiki/pages/metamodel/README.md — the key (`CHG-12`) is derived from the type's prefix and the record's number (ADR-004). It also has the type example in item 1, which no longer matches the code.
  Wiki: must-read wiki/pages/glossary/metamodel.md — a type is a prefix, a workflow, its traits and its `required_on` rules. The new terms `workflow` and `required_on` keep that form.
  Wiki: read wiki/pages/architecture/README.md (the kernel does no IO and uses no adapter crates), wiki/pages/testing/README.md (tests in `tests.rs` child modules, one concept per test)
  Wiki: also used wiki/guidelines.md (600-word limit, folder layout, README item lines), .claude/rules/clean-code.md from the main checkout (hard ceilings, flag arguments)
- 2026-10-11 Leader: worker resubmission @ f27b436. Wiki lines (worker):
  Wiki: must-read wiki/pages/metamodel/README.md — type example and base-record rules; must-read wiki/pages/glossary/metamodel.md — term names
  Wiki: updated wiki/pages/metamodel/README.md, wiki/pages/metamodel/types-and-records.md
- 2026-10-11 Leader: review round 2 — PASS. Wiki lines (reviewer):
  Wiki: must-read wiki/pages/metamodel/README.md — a type is a prefix, a workflow, its traits and its `required_on` rules (ADR-004); its example now lives on the types-and-records page in the serialised form
  Wiki: must-read wiki/pages/glossary/metamodel.md — the term `type` still matches the code; `workflow` and `required_on` are unchanged since round 1
  Wiki: read wiki/pages/metamodel/types-and-records.md (326 words, under the 600 limit; README now 539), records/design/architecture-management/ADR-004-base-record-traits-and-types.md (no serialised shape is prescribed)
  Wiki: also used wiki/guidelines.md (page limits; rule lines vs description)
- 2026-10-11 Leader: merged into release/0.1. Non-blocking left: split Display matches end in unreachable! (no
  exhaustiveness check); base field names not reserved; two multi-refusal tests; Transition and FieldDefinition
  accept unknown keys (handed to TSK-006); README double blank line (librarian).
