---
id: TSK-032
title: "Kernel: built-in traits, modes and record values"
status: completed
requirement: REQ-002
release: 0.2
branch: task/TSK-032-builtin-traits-storage
depends_on: []
scope: [crates/kernel/src/problem.rs, crates/kernel/src/traits/restore/tests.rs, crates/storage/src/record_table.rs, crates/cli/src/commands/records/history.rs, crates/kernel/src/builtin.rs, crates/kernel/src/builtin/**, crates/kernel/src/records.rs, crates/kernel/src/records/**, crates/kernel/src/lib.rs, wiki/pages/metamodel/builtin-traits.md, wiki/pages/metamodel/README.md, wiki/pages/metamodel/record-edits.md, wiki/pages/metamodel/types-and-records.md]
wiki:
  - wiki/pages/architecture/README.md   # the kernel has no IO; the modes and values are plain kernel types
  - wiki/pages/metamodel/fields-and-traits.md   # field names are unique across traits; a built-in value is not a field
  - wiki/pages/development/rust.md   # file size limit, tests in child modules
  - wiki/pages/glossary/metamodel.md   # base record, trait and the terms the new page must use
rounds: { review: 2/3, defect: 0/3 }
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
- 2026-10-13 Leader: worker Exception @ c0ccf23 — option A: problem.rs (two Reasons), traits/restore/tests.rs,
  storage record_table.rs and cli records/history.rs (one line or arm each) added to scope; none overlaps TSK-041.
  Worker choices accepted for review: scope cannot be enforced in 0.2; due enforced = on; due is RFC 3339; blank
  refused; built-in names not reserved (0.1 `assignee` fields keep loading). Wiki lines (worker):
  Wiki: must-read wiki/pages/metamodel/record-edits.md — change_record applies the edits in order and checks the record they leave once; an edit that changes nothing has no event (BuiltinChanged follows this)
  Wiki: must-read wiki/pages/metamodel/types-and-records.md — a title is checked only where given, never in problems, so old records are not locked (the built-in checks follow the same rule)
  Wiki: must-read wiki/pages/metamodel/development.md — stored kernel types refuse unknown keys (ADR-011): BuiltinModes, BuiltinValues, BuiltinModeChanged and the event do, with tests
  Wiki: read wiki/pages/development/reviewing.md, wiki/pages/development/rust.md, wiki/pages/glossary/metamodel.md, wiki/guidelines.md
  Wiki: created wiki/pages/metamodel/builtin-traits.md
  Wiki: updated wiki/pages/metamodel/README.md, wiki/pages/metamodel/record-edits.md, wiki/pages/metamodel/types-and-records.md
  Wiki: missing glossary term "built-in trait" (wiki/pages/glossary/metamodel.md is outside scope)
- 2026-10-13 Leader: review round 1 — CHANGES REQUESTED: (blocking) merging with release/0.2 conflicts in
  types-and-records.md and the merged page is 606 words. Wiki lines (reviewer):
  Wiki: must-read wiki/pages/metamodel/record-edits.md — change_record checks the record its edits leave once, and an edit that changes nothing gives no event; `builtin_event` follows this (no event when from == to)
  Wiki: must-read wiki/pages/metamodel/types-and-records.md — a title is checked only where given, never in `problems`; the built-in checks use the same only-given rule, and this page is where the merge goes over 600 words
  Wiki: must-read wiki/pages/metamodel/development.md — ADR-011: stored kernel types refuse unknown keys; BuiltinModes, BuiltinValues, BuiltinModeChanged and RecordEvent::BuiltinChanged do, and tests show it
  Wiki: read wiki/pages/development/reviewing.md, wiki/guidelines.md, wiki/pages/glossary/metamodel.md, wiki/pages/metamodel/fields-and-traits.md
  Wiki: also used wiki/pages/development/reviewing.md (merge-tree, then checks on the merged result in a detached worktree)
  Wiki: missing nothing says that a page within the word limit on each of two branches can go over it after the merge; I noted this in /home/adam/projects/itil-mngr/agents/reviewer/merge-wiki-word-limit.md for the librarian
- 2026-10-13 Leader: worker resubmission @ c6c52b6 (on merge f8dc91c of release/0.2). Wiki lines as in the first
  submission (unchanged), plus: types-and-records.md now points to builtin-traits.md (592 words).
- 2026-10-13 Leader: review round 2 — PASS. Wiki lines (reviewer):
  Wiki: must-read wiki/pages/metamodel/record-edits.md — change_record checks the record its edits leave once, and an edit that changes nothing gives no event; BuiltinChanged follows this
  Wiki: must-read wiki/pages/metamodel/types-and-records.md — the base record and its Records section, now merged with TSK-030's state categories and pointing to builtin-traits.md
  Wiki: must-read wiki/pages/metamodel/development.md — ADR-011: stored kernel types refuse unknown keys; the built-in modes, values and events do
  Wiki: also used wiki/pages/development/reviewing.md (merge-tree, then checks on the merged result in a detached worktree), /home/adam/projects/itil-mngr/agents/reviewer/merge-wiki-word-limit.md
- 2026-10-13 Leader: merged into release/0.2; `scripts/check.sh` all groups pass.
