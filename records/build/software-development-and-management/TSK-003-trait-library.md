---
id: TSK-003
title: "Kernel: the trait library"
status: completed
requirement: REQ-001
release: 0.1
branch: task/TSK-003-trait-library
depends_on: [TSK-002]
scope: [crates/kernel/**, Cargo.toml, Cargo.lock, wiki/pages/metamodel/**, wiki/pages/glossary/metamodel.md]
wiki:
  - wiki/pages/architecture/README.md   # the kernel stays free of IO and adapters
  - wiki/pages/testing/README.md   # what to test and how
rounds: { review: 1/3 }
approved_by: owner (chat, 2026-10-11 — "All sound good, proceed")
---
## Must read
[worker, reviewer]
- wiki/pages/metamodel/README.md   # trait rules: base traits fixed, unique field names, removal (ADR-005)
- wiki/pages/glossary/metamodel.md   # terms to keep true: base trait, custom trait, field

## Goal
The kernel holds a library of traits — base traits that cannot change and custom traits added at runtime — and keeps
the rules of ADR-005 on it: unique field names, safe edits only, and a removal that first reports its impact.

## Acceptance criteria
```gherkin
Scenario: A custom trait is added
  Given a library with the base trait "planned_window" (planned_start, planned_end)
  When a custom trait "vendor" with a text field "vendor_name" is added
  Then the library lists both, "vendor" marked custom and "planned_window" marked base

Scenario: Field names are unique across the library
  Given the base trait "planned_window" with field "planned_start"
  When a custom trait declaring a field "planned_start" is added
  Then it is refused, naming the field and the trait that already has it

Scenario: Base traits cannot be altered or removed
  When an edit or a removal of "planned_window" is asked
  Then it is refused, saying base traits are fixed

Scenario: Only safe edits of a custom trait
  Given the custom trait "vendor"
  When a field is added, or a label or description changed
  Then the edit is accepted
  But renaming "vendor_name" or changing its kind is refused

Scenario: A removal reports its impact first
  Given the custom trait "vendor" used by the types "change" and "release"
  When its removal is planned
  Then the plan names the types using it and the fields that will be cleared from their records
```

## Constraints
- Kernel only (no IO). Traits carry a key, a name, a description, a version and their field definitions (TSK-002).
- Which base traits exist is not part of this task: the library accepts base traits given to it; the ITIL pack
  (M3) provides them. Tests may define their own.
- A trait is (de)serialisable, for storage (TSK-006) and TOML export (M3).
- Record counts per type are not known to the kernel; the storage task adds them to the impact (TSK-006).

## Out of scope
- Types and records (TSK-005), storage (TSK-006), CLI, derived values of base traits.

## Testing notes
- Unit tests in the kernel crate, one per scenario.

## Release notes
- A trait library with fixed base traits, custom traits, unique field names and safe edits.

## Log
- 2026-10-11 Leader: created from REQ-001 §2.2 and ADR-005.
- 2026-10-11 Leader: review round 1 — CHANGES REQUESTED (two unmarked clean-code limits). Reviewer question on
  narrowing edits decided by the Leader within ADR-005 ("add a field, change a label or a description; no rename, no
  kind change"): safe edits are exactly those three; any other change to an existing field is refused, and an added
  field must not be `required`. Sent to the worker with the findings.
- 2026-10-11 Leader: worker submission @ db4bbce. Wiki lines (worker):
  Wiki: must-read wiki/pages/metamodel/README.md — ADR-005 rules: base traits are fixed, a field name is unique among all field names, removing a custom trait clears its fields
  Wiki: must-read wiki/pages/glossary/metamodel.md — used the terms base trait, custom trait and field (and kept them true in the code and docs)
  Wiki: read wiki/pages/architecture/README.md (the kernel is free of IO and adapters; the new code adds no dependencies) and wiki/pages/testing/README.md
  Wiki: updated wiki/pages/metamodel/README.md (added a "Trait library (built)" section, extended the `covers:` list to the traits module, and replaced the forward reference to TSK-003 in the field-validation text)
  Wiki: also used .claude/rules/clean-code.md (functions of 20 lines or fewer, tests in their own file, step-down order)
- 2026-10-11 Leader: review round 1 wiki lines (reviewer):
  Wiki: must-read wiki/pages/metamodel/README.md — ADR-005: a field name is unique among all field names, and base traits cannot be removed or altered. Both are checked in `check_names_free` and `custom_trait`, and verified.
  Wiki: must-read wiki/pages/glossary/metamodel.md — base trait, custom trait and field are used with the meanings the glossary gives them in `TraitOrigin`, the docs and the new wiki section.
  Wiki: read wiki/pages/architecture/README.md (no new dependency, no IO in the kernel), wiki/pages/testing/README.md (trait changes and removals are risky logic and are covered by one test per scenario)
  Wiki: also used .claude/rules/clean-code.md, wiki/pages/development/README.md (points to it)
- 2026-10-11 Leader: worker resubmission @ 6313f1f. Wiki lines (worker):
  Wiki: must-read wiki/pages/metamodel/README.md — ADR-005 safe edits: add a field or change label or description; no rename, no kind change
  Wiki: must-read wiki/pages/glossary/metamodel.md — base trait, custom trait and field terms kept
  Wiki: updated wiki/pages/metamodel/README.md (safe-edit rule, wrapping, `covers:`)
  Wiki: also used .claude/rules/clean-code.md (rules 1 and 11 and the exceptions clause), wiki/guidelines.md (page word limit and front matter form)
- 2026-10-11 Leader: review round 2 — PASS. Wiki lines (reviewer):
  Wiki: must-read wiki/pages/metamodel/README.md — ADR-005: only safe edits of a custom trait, base traits fixed, field names unique across the library. All checked in `check_safe_field_edit`, `custom_trait` and `check_names_free`.
  Wiki: must-read wiki/pages/glossary/metamodel.md — base trait, custom trait and field keep the glossary's meanings in the code and in the rewritten wiki paragraph.
  Wiki: read wiki/pages/architecture/README.md, wiki/pages/testing/README.md
  Wiki: also used .claude/rules/clean-code.md (rules 1, 11, 15 and the Exceptions clause), wiki/guidelines.md (front matter form)
- 2026-10-11 Leader: merged into release/0.1. Open for the owner: may a marked clean-code exception exceed the
  30-line ceiling (`Display for TraitError` is 48 lines)? Non-blocking left: the rename test no longer asserts the
  unchanged trait; NaN min/max would block edits (TOML import, M3).
