---
id: TSK-032
title: "Kernel: built-in traits, modes and record values"
status: working
requirement: REQ-002
release: 0.2
branch: task/TSK-032-builtin-traits-storage
depends_on: []
scope: [crates/kernel/src/builtin.rs, crates/kernel/src/builtin/**, crates/kernel/src/records.rs, crates/kernel/src/records/**, crates/kernel/src/lib.rs, wiki/pages/metamodel/builtin-traits.md, wiki/pages/metamodel/README.md, wiki/pages/metamodel/record-edits.md, wiki/pages/metamodel/types-and-records.md]
wiki:
  - wiki/pages/architecture/README.md   # the kernel has no IO; the modes and values are plain kernel types
  - wiki/pages/metamodel/fields-and-traits.md   # field names are unique across traits; a built-in value is not a field
  - wiki/pages/development/rust.md   # file size limit, tests in child modules
  - wiki/pages/glossary/metamodel.md   # base record, trait and the terms the new page must use
rounds: { review: 0/3, defect: 0/3 }
approved_by: owner (chat, 2026-10-13 — REQ-002 "approved")
---
## Must read
[worker, reviewer]
- wiki/pages/metamodel/record-edits.md   # closest model: `change_record`, its edits and events, which gain the built-in values
- wiki/pages/metamodel/types-and-records.md   # the base record, the record keys and what a move keeps
- wiki/pages/metamodel/development.md   # ADR-011: the new events refuse unknown keys and read back what was written

## Goal
The kernel knows the built-in traits scope, assignment and due, their modes off, on and enforced, and checks and logs their values on any record (REQ-002 §2.1). Storage persists them in TSK-042.

## Acceptance criteria
```gherkin
Scenario: Modes decide what a record may hold
  Given scope off and assignment on
  When a record change gives a scope, or an assignee and a group
  Then the scope is refused naming scope; the assignee and group are accepted and each gives an event

Scenario: Values are base values
  Then any record of any type can hold them, they are not fields of a type, and a record keeps them through moves

Scenario: Enforced is a separate check
  Given assignment enforced and a list of known users and groups
  When an unknown assignee or group is given
  Then it is refused naming it; with assignment on any text is accepted

Scenario: Values must be known
  Given lists of known scopes, users and groups
  When a record is given a scope not in the list (scope on), or an unknown assignee or group (assignment enforced)
  Then it is refused naming the unknown value

Scenario: Events read back
  Then the new events refuse unknown keys and read back what was written (ADR-011)
```

## Constraints
- No IO. Built-in traits apply to every record of every type when on; their logic is code (ADR-006).
- Crate roots (`lib.rs`): only this task's own lines (ADR-012). Stored data refuses unknown keys and reads back
  what was written (ADR-011). Tests use temporary database files, never the default one.

## Out of scope
- Storage, migration and columns (TSK-042); CLI (TSK-033); users, groups, scopes as data (TSK-034, TSK-043).

## Testing notes
- Kernel unit tests.

## Release notes
- Built-in traits: scope, assignment and due, each off, on or enforced.

## Log
- 2026-10-13 Leader: created from REQ-002 (v0.2 plan).
- 2026-10-13 Leader: changed after the librarian's references batch @ 095c2c4 (scope, dependencies or criteria).
- 2026-10-13 Leader: referenced (librarian @ 095c2c4); dispatched on its branch.
