---
id: TSK-008
title: "Kernel: reserved base field names, compiler-checked error messages"
status: submitted
requirement: REQ-001
release: 0.1
branch: task/TSK-008-reserved-names
depends_on: []
scope: [crates/kernel/src/traits.rs, crates/kernel/src/traits/**, crates/kernel/src/types.rs, crates/kernel/src/types/**, wiki/pages/metamodel/fields-and-traits.md, wiki/pages/metamodel/development.md]
wiki:
  - wiki/pages/glossary/metamodel.md   # terms: base trait, field, field kind
  - wiki/pages/development/rust.md   # style limits and unit tests in tests.rs child modules
rounds: { review: 0/3, defect: 0/3 }
approved_by: owner (chat, 2026-10-11 — M2 scope "3. ok")
---
## Must read
[worker, reviewer]
- wiki/pages/metamodel/fields-and-traits.md   # closest model: field-name uniqueness (ADR-005) and check_trait_fields
- wiki/pages/metamodel/types-and-records.md   # a type's own fields and base record fields; where its checks live
- wiki/pages/metamodel/development.md   # exhaustive error Display, no unreachable!; the unreserved base names found in review
- wiki/pages/architecture/README.md   # the kernel's place and its rules (ADR-008, ADR-006)

## Goal
No trait or type can declare a field named like a base record field, and every kernel error has a message the
compiler checks, so a new error can never panic when shown (follow-ups of the M1 reviews; ADR-005).

## Acceptance criteria
```gherkin
Scenario: A trait field may not take a base record field's name
  Given the base record fields id, key, type, number, title, description, state, created_at, updated_at and tags
  When a custom trait declares a field "state", or an edit adds a field "title"
  Then it is refused, naming the field and saying it belongs to the base record

Scenario: A type's own field may not take a base record field's name
  When a type declares an own field "description"
  Then it is refused the same way

Scenario: Every error has a message the compiler checks
  Given the kernel's trait and type error types
  Then each variant's message comes from a match with no catch-all arm and no unreachable!
  And adding a variant without a message fails to compile
```

## Constraints
- Kernel only; the trait and type parts (TSK-007 changes the records part at the same time). No new dependency.
- Base traits given to the library are checked too.
- Clean-code limits apply: functions under 20 lines (30 at most with a marked exception), files under 200.

## Out of scope
- Storage, CLI, the records part of the kernel.

## Testing notes
- Kernel unit tests; the compile-time scenario is shown by the code (the reviewer checks the matches).

## Release notes
- Field names of the base record are reserved.

## Log
- 2026-10-11 Leader: created from the TSK-005 review follow-ups (reserved names, exhaustive messages).
