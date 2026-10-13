---
id: TSK-035
title: "Turning assignment on in a 0.1 database"
status: completed
requirement: REQ-002
release: 0.2
branch: task/TSK-035-assignment-from-01
depends_on: [TSK-033, TSK-043]
scope: [crates/kernel/src/builtin.rs, crates/kernel/src/lib.rs, wiki/pages/storage/persisting/removal.md, crates/storage/src/builtin*.rs, crates/storage/src/builtin/**, crates/kernel/src/builtin/**, crates/storage/tests/builtin_upgrade*.rs, crates/cli/tests/builtin_upgrade*.rs, wiki/pages/metamodel/builtin-traits.md, wiki/pages/cli/setup/builtin.md]
wiki:
  - wiki/pages/cli/records.md   # `record show` and `history`, where the moved values appear
  - wiki/pages/storage/README.md   # opening a file made by 0.1; the schema
  - wiki/pages/metamodel/development.md   # ADR-011: write/read symmetry for the events of the move
  - wiki/pages/cli/pack.md   # the pack that made the 0.1 database
  - wiki/pages/testing/README.md   # a 0.1-shaped database in storage tests
rounds: { review: 2/3, defect: 0/3 }
approved_by: owner (chat, 2026-10-13 — REQ-002 "approved")
---
## Must read

[worker, reviewer]
- wiki/pages/storage/persisting/removal.md   # closest model: detaching a trait from types and clearing its values in one transaction, logged
- wiki/pages/metamodel/fields-and-traits.md   # removing a trait, restoring it, and the log that keeps the removed values (ADR-005)
- wiki/pages/metamodel/itil-pack.md   # the old `assignment` trait and the pack types that use it
- wiki/pages/storage/persisting/records.md   # events saved with the change

[tester]
- wiki/pages/metamodel/itil-pack.md   # which pack types carry the old assignment trait
- wiki/pages/cli/traits.md   # what a trait removal's impact and refusal look like

## Goal
A database made by 0.1, whose pack types have the old assignment trait, can turn the built-in assignment on without losing a value (REQ-002 §2.1).

## Acceptance criteria
```gherkin
Scenario: Values move
  Given a 0.1 database with INC-1 assignee adam and group dba in the old assignment trait
  When assignment is turned on
  Then INC-1 has assignee adam and group dba as built-in values, the old trait is detached from every type and gone,
    and the history shows the move

Scenario: One step
  When the move is refused (e.g. assignment enforced and a value names an unknown user)
  Then nothing changes and the refusal names the records and values

Scenario: Nothing to move
  Given a database without the old trait
  When assignment is turned on
  Then it is on, nothing else changes
```

## Constraints
- One transaction; removed values stay in the log (ADR-005).
- Crate roots (`lib.rs`): only this task's own lines (ADR-012). Stored data refuses unknown keys and reads back
  what was written (ADR-011). Tests use temporary database files, never the default one.

## Out of scope
- Other 0.1 traits.

## Testing notes
- Storage tests with a 0.1-shaped database; one binary test.

## Release notes
- 0.1 databases keep their assignees when built-in assignment is turned on.

## Log
- 2026-10-13 Leader: created from REQ-002 (v0.2 plan).
- 2026-10-13 Leader: dispatched (wave 4) after TSK-033.
- 2026-10-13 Leader: worker submission @ e9b319e (tried on a real v0.1.0 database). Wiki lines (worker):
  Wiki: must-read wiki/pages/storage/persisting/removal.md — nothing may be logged between the field_cleared run and trait_removed, or restore gives back fewer values; the moved builtin_changed events are logged before the run
  Wiki: must-read wiki/pages/metamodel/fields-and-traits.md — base traits are fixed (library refuses their removal) and restore re-adds a trait as custom from its TraitRemoval
  Wiki: must-read wiki/pages/metamodel/itil-pack.md — 0.1's pack gave all six types the assignment trait (assignee, assignment_group)
  Wiki: must-read wiki/pages/storage/persisting/records.md — events are applied and saved with the record in the same transaction (apply_and_log, record_table::update)
  Wiki: read wiki/pages/metamodel/builtin-traits.md, wiki/pages/storage/builtin.md, wiki/pages/cli/setup/builtin.md, wiki/pages/development/reviewing.md, agents/reviewer/old-release-database.md
  Wiki: updated wiki/pages/metamodel/builtin-traits.md (new section "The old assignment trait of 0.1")
  Wiki: updated wiki/pages/cli/setup/builtin.md (new section "A database made by 0.1": output, history lines, refusal)
  Wiki: updated wiki/pages/storage/builtin.md (outside scope, ADR-012: set_builtin_mode now also moves the old trait; new section and covers crates/storage/src/builtin/**)
  Wiki: updated wiki/pages/metamodel/itil-pack.md (outside scope, ADR-012: "A 0.1 database keeps its trait" is now true only until assignment is turned on)
- 2026-10-13 Leader: review round 1 — CHANGES REQUESTED: (blocking) a 22-line function; a custom trait keyed
  `assignment` is removed silently. Decisions: only the 0.1 trait with origin base is moved (a restored or user trait
  is left alone); kernel builtin.rs and lib.rs (own lines) and wiki storage/persisting/removal.md (pointer to the copy
  that keeps the restore order) added to scope. Wiki lines (reviewer):
  Wiki: must-read wiki/pages/storage/persisting/removal.md — restore finds the cleared values by position, the unbroken run of `field_cleared` events right before `trait_removed`. The move keeps this order (builtin_changed first), and restore works on a real 0.1 file.
  Wiki: must-read wiki/pages/metamodel/fields-and-traits.md — the library refuses every removal of a base trait ("base traits are fixed"), and a restored trait comes back custom. This explains the trial custom copy and points to the base origin as the way to tell 0.1's trait apart (item 2).
  Wiki: must-read wiki/pages/metamodel/itil-pack.md — until 0.2 the pack gave every type an `assignment` trait (`assignee`, `assignment_group`). The edit made outside scope ("keeps its trait until assignment is turned on") is now true and named in the submission.
  Wiki: must-read wiki/pages/storage/persisting/records.md — one immediate transaction with its events in it, and a refusal saves nothing. On the real file the refused move kept the modes and the history unchanged.
  Wiki: read wiki/pages/development/reviewing.md, wiki/pages/metamodel/builtin-traits.md, wiki/pages/storage/builtin.md, wiki/pages/cli/setup/builtin.md
  Wiki: also used agents/reviewer/old-release-database.md, agents/reviewer/builtin-values-probes.md, agents/reviewer/merge-wiki-word-limit.md
  Wiki: missing — removal.md names only `removal.rs` as the code that keeps the restore order. `builtin/assignment_move.rs` now keeps it too.
- 2026-10-13 Leader: worker resubmission @ f40e1d1 (on merge e93dcbc with TSK-037). Wiki lines (worker):
  Wiki: must-read wiki/pages/storage/persisting/removal.md — the restore order relies on the unbroken field_cleared run before trait_removed; the pointer to the copy in builtin/assignment_move.rs is now on that page
  Wiki: must-read wiki/pages/metamodel/fields-and-traits.md — a restore adds the trait back as custom (add_custom), so base origin tells the 0.1 trait apart from a restored one
  Wiki: must-read wiki/pages/metamodel/itil-pack.md — 0.1's pack loaded `assignment` as a base trait
  Wiki: must-read wiki/pages/storage/persisting/records.md — events are applied and saved with the record in one transaction
  Wiki: updated wiki/pages/metamodel/builtin-traits.md (only a base trait is the old one; a custom one, a user's or a restored one, is left alone; Leader decision)
  Wiki: updated wiki/pages/storage/builtin.md (restored trait left alone; the copy of the removal order; new test files)
  Wiki: updated wiki/pages/storage/persisting/removal.md (pointer to the copy in builtin/assignment_move.rs, now in scope)
- 2026-10-13 Leader: review round 2 — PASS (real v0.1.0 file re-tried). Merged into release/0.2; checks pass.
