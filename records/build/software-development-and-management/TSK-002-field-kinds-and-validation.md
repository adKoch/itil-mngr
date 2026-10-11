---
id: TSK-002
title: "Kernel: field kinds and declared validation"
status: submitted
requirement: REQ-001
release: 0.1
branch: task/TSK-002-field-validation
depends_on: [TSK-001]
scope: [crates/kernel/**, Cargo.toml, Cargo.lock, wiki/pages/metamodel/**]
wiki:
  - wiki/pages/glossary/metamodel.md   # terms: field, trait, type
  - wiki/pages/testing/README.md   # what to test and how
rounds: { review: 0/3 }
approved_by: owner (chat, 2026-10-11 — "All sound good, proceed")
---
## Must read
[worker, reviewer]
- wiki/pages/metamodel/README.md   # field kinds and the declared-validation rule (ADR-006)
- wiki/pages/architecture/README.md   # the kernel stays free of IO and adapters

## Goal
The kernel can check a set of field values against their field definitions — a field kind plus declared checks —
and report every problem at once, so traits, types and records (TSK-003, TSK-005) validate the same way (ADR-006).

## Acceptance criteria
```gherkin
Scenario: Values of each kind are accepted
  Given field definitions of every kind: text, markdown, number, bool, datetime, enum, user reference, record
    reference, and a list of one of these
  When each gets a value of its kind
  Then validation reports no problem

Scenario: A value of the wrong kind is refused
  Given a datetime field "planned_start"
  When it gets the value "next tuesday"
  Then validation reports one problem naming "planned_start" and the expected kind

Scenario: Declared checks are applied
  Given an enum field "risk" with values low, moderate, high, and a number field "impact" with min 1 and max 3
  When "risk" is "extreme" and "impact" is 5
  Then validation reports both problems, each naming its field and its check

Scenario: One field must come after another
  Given "planned_end" declared after "planned_start"
  When planned_start is 2026-11-02T10:00Z and planned_end is 2026-11-02T09:00Z
  Then validation reports that planned_end must be after planned_start

Scenario: Required fields
  Given a required field "title_suffix" without a value and an optional field without a value
  Then validation reports only the required one
```

## Constraints
- Kernel only: no IO, no clock read; values arrive as JSON values (serde_json), datetimes as RFC 3339 strings.
- The declared checks are exactly those of ADR-006: kind, `required`, `min`/`max`, `after`, enum values;
  `required_on` (per state) comes with types in TSK-005. No expression language.
- Field definitions must be (de)serialisable, since traits are stored and exported (TOML) later.
- Crate versions go in the root `Cargo.toml` `[workspace.dependencies]` (wiki rust.md); the root `Cargo.toml` and
  `Cargo.lock` are shared with the task running at the same time: change only dependency lines there; on a merge
  conflict keep both sides' crates and regenerate the lock.

## Out of scope
- Traits, types, records, storage, CLI.

## Testing notes
- Unit tests in the kernel crate; each scenario observable as a list of problems with field name and reason.

## Release notes
- Fields are checked by kind and by declared rules, with every problem reported at once.

## Log
- 2026-10-11 Leader: created from REQ-001 §2.1 and ADR-006.
- 2026-10-11 Leader: root Cargo.toml added to scope; TSK-001 put crate versions in [workspace.dependencies].
