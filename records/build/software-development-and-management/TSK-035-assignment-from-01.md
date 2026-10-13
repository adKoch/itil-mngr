---
id: TSK-035
title: "Turning assignment on in a 0.1 database"
status: submitted
requirement: REQ-002
release: 0.2
branch: task/TSK-035-assignment-from-01
depends_on: [TSK-033, TSK-034]
scope: [crates/storage/src/builtin*.rs, crates/storage/src/builtin/**, crates/kernel/src/builtin/**, crates/storage/tests/builtin_upgrade*.rs, crates/cli/tests/builtin_upgrade*.rs, wiki/pages/metamodel/builtin-traits.md, wiki/pages/cli/builtin.md]
wiki:
rounds: { review: 0/3, defect: 0/3 }
approved_by: owner (chat, 2026-10-13 — REQ-002 "approved")
---
## Must read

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
