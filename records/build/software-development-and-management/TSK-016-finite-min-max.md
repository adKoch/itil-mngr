---
id: TSK-016
title: "Kernel: min and max must be finite numbers"
status: completed
requirement: REQ-001
release: 0.1
branch: task/TSK-016-finite-min-max
depends_on: []
scope: [crates/kernel/src/traits/error.rs, crates/kernel/src/traits/tests.rs, crates/kernel/src/types/tests.rs, crates/kernel/src/field.rs, crates/kernel/src/field/**, crates/kernel/src/validation.rs, crates/kernel/src/validation/**, crates/kernel/src/traits/fields.rs, crates/kernel/src/traits/tests/**, crates/kernel/src/types/tests/**, wiki/pages/metamodel/fields-and-traits.md, wiki/pages/metamodel/development.md]
wiki:
  - wiki/pages/metamodel/types-and-records.md   # a type declares own fields; the check must cover them too
  - wiki/pages/storage/development.md   # why non-finite floats are lost: storage writes them as JSON null
  - wiki/pages/development/rust.md   # kernel unit-test layout and style limits
rounds: { review: 0/3, defect: 0/3 }
approved_by: owner (chat, 2026-10-11 — M2 scope "3. ok"; ADR-011 rule 3)
---
## Must read
[worker, reviewer]
- wiki/pages/metamodel/fields-and-traits.md   # closest model and a page this task edits: field kinds, min/max, field checks
- wiki/pages/metamodel/development.md   # ADR-011 rule 3 (write/read symmetry): accept nothing storage cannot read back

## Goal
A field definition with a `min` or `max` that is not a finite number (NaN, infinity, from TOML) is refused, so what
is stored is what was written (ADR-011 rule 3; found in the TSK-011 review: `min = nan` was accepted and then lost,
because storage writes non-finite floats as JSON null).

## Acceptance criteria
```gherkin
Scenario: A non-finite min or max is refused in a trait
  Given a custom trait with a number field whose min is NaN, or whose max is infinity
  When it is added, or an edit adds such a field
  Then it is refused, naming the field and the check

Scenario: The same in a type's own fields
  When a type declares an own number field with min NaN
  Then it is refused the same way

Scenario: Finite limits still work
  Given a number field with min 1 and max 3
  Then it is accepted and validates values as before
```

## Constraints
- Kernel only (the check sits where field definitions are checked, so traits and types share it); no IO, no new
  dependency. Write/read symmetry (ADR-011): nothing storage cannot read back exactly is accepted.

## Out of scope
- Storage and CLI changes.

## Testing notes
- Kernel unit tests; NaN and infinity built in Rust (`f64::NAN`, `f64::INFINITY`).

## Release notes
- Field limits must be real numbers.

## Log
- 2026-10-11 Leader: created from the TSK-011 review (finding 3).
- 2026-10-11 Leader: worker submission @ 3d0f763; edits to traits/error.rs, traits/tests.rs, types/tests.rs accepted
  and added to scope. Wiki lines (worker):
  Wiki: must-read wiki/pages/metamodel/fields-and-traits.md — field validation and the trait refusal list live there (updated)
  Wiki: must-read wiki/pages/metamodel/development.md — ADR-011 rule 3 (write/read symmetry), and the note on NaN min/max breaking trait edit comparison (updated)
  Wiki: read wiki/pages/metamodel/types-and-records.md, wiki/pages/storage/development.md, wiki/pages/development/rust.md
  Wiki: updated wiki/pages/metamodel/fields-and-traits.md, wiki/pages/metamodel/development.md
- 2026-10-11 Leader: review — PASS (round 1). Wiki lines (reviewer):
  Wiki: must-read wiki/pages/metamodel/fields-and-traits.md — field checks and the trait refusal list live there; the page now lists the non-finite min/max refusal (`TraitError::LimitNotFinite`).
  Wiki: must-read wiki/pages/metamodel/development.md — ADR-011 rule 3 (accept nothing storage cannot read back), and the note that a NaN min/max breaks trait edit comparison; the note is updated to say it is now refused.
  Wiki: read wiki/pages/metamodel/types-and-records.md (a type's own fields share the check, via `TypeError::OwnField`)
  Wiki: read wiki/pages/storage/development.md and wiki/pages/development/rust.md (the worker's note that storage writes non-finite floats as JSON null; kernel unit-test layout)
- 2026-10-11 Leader: merged into release/0.1.
