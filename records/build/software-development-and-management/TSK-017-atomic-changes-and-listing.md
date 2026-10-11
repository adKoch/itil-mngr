---
id: TSK-017
title: "Kernel and storage: several field changes at once, record listing, clearing checked"
status: completed
requirement: REQ-001
release: 0.1
branch: task/TSK-017-atomic-changes-and-listing
depends_on: []
scope: [crates/kernel/src/records.rs, crates/kernel/src/records/**, crates/kernel/src/lib.rs, crates/storage/src/record_changes.rs, crates/storage/src/record_table.rs, crates/storage/src/event_log.rs, crates/storage/src/lib.rs, crates/storage/tests/records_*.rs, crates/storage/tests/refused_changes.rs, wiki/pages/storage/persisting.md, wiki/pages/metamodel/types-and-records.md]
wiki:
  - wiki/pages/storage/README.md   # schema, events table, opening; the listing reads from here
  - wiki/pages/architecture/README.md   # kernel validates, storage persists; dependency rules
  - wiki/pages/development/rust.md   # style limits, crate roots (ADR-012), test layout
  - wiki/pages/glossary/metamodel.md   # terms: record, key, event log
rounds: { review: 1/3, defect: 0/3 }
approved_by: owner (chat, 2026-10-11 — M3 plan "ok")
---
## Must read
[worker, reviewer]
- wiki/pages/storage/persisting.md   # closest model: kernel accepts, one immediate transaction with its events; this task extends it
- wiki/pages/metamodel/types-and-records.md   # records, events and the checks a change goes through; this task changes it
- wiki/pages/metamodel/development.md   # write/read symmetry (ADR-011): clearing is checked the same on every path
- wiki/pages/storage/development.md   # checks on write, immediate transactions, testing storage

[tester]
- wiki/pages/testing/README.md   # layers and temporary databases
- wiki/pages/metamodel/types-and-records.md   # what a record change and its events are

## Goal
Several field changes to one record are checked and saved as one change, so a script never sees a half-applied
update; records can be listed straight from storage; clearing a field the record cannot have is refused (follow-ups
from the TSK-012 and TSK-013 reviews; REQ-001 §2.4).

## Acceptance criteria
```gherkin
Scenario: Changes valid only together are accepted together
  Given CHG-1 with planned_start 09:00 and planned_end 10:00
  When planned_end 08:30 and planned_start 08:00 are applied as one change
  Then it is accepted, the record holds both values, and the log has one event per changed field

Scenario: A refused change saves nothing and lists every problem
  Given CHG-1
  When one change sets planned_end before planned_start and a number above its max
  Then it is refused listing both problems, and the record and its log are unchanged

Scenario: Records are listed from storage
  Given records of several types, one number taken by a refused creation
  Then the records of a type, or all records, are returned in key order in one call

Scenario: Clearing is checked
  When a field the record's type does not have is cleared
  Then it is refused naming the field
  And clearing a field that holds no value changes nothing and logs nothing
```

## Constraints
- The kernel validates; storage applies a change and its events in one immediate transaction (ADR-008).
- Existing storage calls keep working, so the CLI builds unchanged (its use of the new calls is TSK-020).
- Also from the TSK-013 review: no SQL text is built from a mode passed as a string (`event_log.rs` `payloads_of`).
- Crate roots (`lib.rs`): only this task's own `mod`/`pub use` lines (ADR-012).

## Out of scope
- CLI changes (TSK-020).

## Testing notes
- Kernel unit tests and storage integration tests on temporary database files.

## Release notes
- Several fields of a record can be changed in one step, all or nothing.

## Log
- 2026-10-11 Leader: created from the TSK-012 review (findings 1b, 3, 5) and the TSK-013 review (finding 1).
- 2026-10-11 Leader: dispatched on its branch @ 745b854.
- 2026-10-11 Leader: worker submission @ 6affce9 (cli/records.md corrected outside scope under ADR-012). Wiki lines (worker):
  Wiki: must-read wiki/pages/storage/persisting.md — storage asks the kernel to accept and writes the result and its events in one immediate transaction (`Database::write`); change_fields and move_record follow it through one `save` helper
  Wiki: must-read wiki/pages/metamodel/types-and-records.md — the known gap (clearing an unknown name accepted, empty clear logging a no-op event) is the behaviour this task closes; the gap note is replaced with the new rules
  Wiki: must-read wiki/pages/metamodel/development.md — ADR-011 write/read symmetry: clearing is checked in Schema::change_fields, which both change_field and change_fields (kernel and storage) go through, so every path has the check
  Wiki: must-read wiki/pages/storage/development.md — tests run on temporary database files (TempDir) and a refusal is tested by checking that the record and its log stay unchanged
  Wiki: read wiki/pages/development/rust.md, .claude/rules/clean-code.md
  Wiki: updated wiki/pages/storage/persisting.md, wiki/pages/metamodel/types-and-records.md
  Wiki: updated wiki/pages/cli/records.md (outside scope, made untrue by this change, ADR-012)
- 2026-10-11 Leader: review round 1 — PASS. Note 1: scenario 3's "number taken by a refused creation" cannot happen
  (refusals roll their number back); the gap was made with `take_next_number`, which meets the intent. Findings 2 and
  4 (bound the edit count from the command line; stale comment; what a no-op set prints) → TSK-020. Wiki lines (reviewer):
  Wiki: must-read wiki/pages/storage/persisting.md — each Database method has the kernel accept the change, then writes the result and its events in one immediate transaction; a refusal leaves no row, event or taken number. I used this for criterion 2 and for the scenario 3 note.
  Wiki: must-read wiki/pages/metamodel/types-and-records.md — every change is checked as the whole record it leaves behind (`Schema::problems`: field rules, `UnknownField`, `RequiredOnState`). That is why a set to an unknown name is still caught, while clearing one needs its own check.
  Wiki: must-read wiki/pages/metamodel/development.md — a rule checked on read must also be checked on write (ADR-011). I checked that refusing to clear an unknown name cannot strand a record that is read back with a leftover field.
  Wiki: must-read wiki/pages/storage/development.md — "Checks on write": each method re-adds stored definitions through the kernel. That is why `records_of_type` loading the catalog to refuse an unknown type fits the pattern.
  Wiki: read .claude/rules/clean-code.md, wiki/pages/development/rust.md (unit tests in child module files; `tests/edits.rs` as a child of `tests.rs` complies)
  Wiki: also used agents/reviewer/storage-pack-first-open.md (what TSK-019 added to persisting.md, for the merge check)
- 2026-10-11 Leader: merged into release/0.1; `scripts/check.sh` all groups pass.
