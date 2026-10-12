---
id: TSK-022
title: "Undo a trait removal: itil trait restore"
status: completed
requirement: REQ-001
release: 0.1
branch: task/TSK-022-trait-restore
depends_on: [TSK-017]
scope: [crates/kernel/src/traits.rs, crates/kernel/src/traits/**, crates/kernel/src/types/**, crates/kernel/src/lib.rs, crates/storage/src/removal.rs, crates/storage/src/restore.rs, crates/storage/src/restore/**, crates/storage/src/lib.rs, crates/storage/tests/trait_restore*.rs, crates/cli/src/commands/traits/**, crates/cli/tests/traits*.rs, wiki/pages/cli/traits.md, wiki/pages/metamodel/fields-and-traits.md, wiki/pages/storage/persisting.md, wiki/pages/metamodel/types-and-records.md]
wiki:
  - wiki/pages/metamodel/development.md   # stored data re-read through the kernel; unknown keys refused (ADR-011)
  - wiki/pages/storage/development.md   # checks on write, immediate transactions, testing storage
  - wiki/pages/storage/README.md   # events table and how trait removals are stored
  - wiki/pages/glossary/metamodel.md   # terms: event log, required_on, base trait
  - wiki/pages/architecture/README.md   # kernel decides, storage persists
rounds: { review: 1/3, defect: 0/3 }
approved_by: owner (chat, 2026-10-11 — M3 plan "ok", question 4 (a))
---
## Must read
[worker, reviewer]
- wiki/pages/storage/persisting.md   # closest model: trait removal, its impact and events in one transaction; restore reverses it
- wiki/pages/cli/traits.md   # the removal command, impact output and --yes; restore follows it
- wiki/pages/metamodel/fields-and-traits.md   # trait library, removal clears fields, field-name uniqueness
- wiki/pages/metamodel/types-and-records.md   # type attachments, required_on, record events

[tester]
- wiki/pages/cli/traits.md   # the removal and its impact output
- wiki/pages/testing/README.md   # binary and storage tests on temporary databases

## Goal
A trait removal can be undone: the trait, its place in types and `required_on` rules, and the cleared values come
back from the event log (REQ-001 §2.6, ADR-005).

## Acceptance criteria
```gherkin
Scenario: The restore shows its impact first
  Given "vendor" used by "change", removed with `--yes` while CHG-1 held vendor_name "Acme"
  When `itil trait restore vendor` runs
  Then the impact is printed (types to re-attach, rules, records whose values come back) and nothing changes

Scenario: The restore brings everything back
  When `itil trait restore vendor --yes` runs
  Then the trait, its type attachments and required_on rules are back, CHG-1 holds vendor_name "Acme" again,
    and CHG-1's history shows the value coming back

Scenario: A restore that would clash is refused
  Given a field name or the trait key taken since the removal
  When the trait is restored
  Then it is refused with exit code 1 naming the clash, and nothing changes

Scenario: Only a removed trait can be restored
  When a trait that is present, or was never removed, is restored
  Then it is refused naming it; the most recent removal of a key is the one restored

Scenario: The restore is kept
  When the database is opened again
  Then the restored trait and values read back
```

## Constraints
- The kernel decides what can be restored; storage restores in one transaction with its events.
- Crate roots (`lib.rs`): only this task's own lines (ADR-012).

## Out of scope
- Undo of other changes, restoring a removed type.

## Testing notes
- Kernel unit tests, storage integration tests, binary tests.

## Release notes
- `itil trait restore` undoes a trait removal, values included.

## Log
- 2026-10-11 Leader: created from REQ-001 §2.6; owner decision 2026-10-11 ("ok"): `itil trait restore <key>` with
  impact first and `--yes`. Status proposed until TSK-017 merges (both change the kernel records module's events).
- 2026-10-11 Leader: scope widened to the wiki pages the librarian flagged (references batch @ 6e0c97a).
- 2026-10-11 Leader: TSK-017 merged; ready for dispatch.
- 2026-10-11 Leader: dispatched on its branch @ 0ba4d8d.
- 2026-10-11 Leader: worker submission @ ad94826 (storage/README.md corrected outside scope under ADR-012). Wiki lines (worker):
  Wiki: must-read wiki/pages/storage/persisting.md — remove_trait logs one field_cleared per value plus a trait_removed entry holding the trait and the plan, all in one transaction; restore reads exactly those back and writes in one `Database::write` transaction
  Wiki: must-read wiki/pages/cli/traits.md — remove shows the impact without --yes and acts with --yes, refusals exit with 1; restore follows the same pattern
  Wiki: must-read wiki/pages/metamodel/fields-and-traits.md — add_custom keeps the given version (the restore needs it) and field names are unique across traits and types' own fields (check_trait_fields)
  Wiki: must-read wiki/pages/metamodel/types-and-records.md — FieldCleared carries the old value and trait for undo; Record::apply replays events, used to put the values back
  Wiki: read wiki/pages/storage/README.md
  Wiki: updated wiki/pages/storage/persisting.md, wiki/pages/cli/traits.md, wiki/pages/metamodel/fields-and-traits.md, wiki/pages/metamodel/types-and-records.md
  Wiki: updated wiki/pages/storage/README.md (outside scope, ADR-012: the list of schema-change event kinds)
- 2026-10-11 Leader: review round 1 — PASS. Non-blocking → follow-up before the RC: restore and removal repeat
  their record and type loops (rule 17); `records_cleared_by` is quadratic in the records cleared; no test pins
  the removal's event order that restore relies on. Wiki lines (reviewer):
  Wiki: must-read wiki/pages/storage/persisting.md — removal logs one `field_cleared` per cleared value plus a `trait_removed` entry holding the trait and the plan, in one transaction; restore relies on that order.
  Wiki: must-read wiki/pages/cli/traits.md — without `--yes` the remove command shows the impact and changes nothing, refusals exit with code 1; I checked that restore does the same.
  Wiki: must-read wiki/pages/metamodel/fields-and-traits.md — field names are unique across traits and types' own fields; the restore refuses with FieldNameTaken / FieldNameTakenByType.
  Wiki: must-read wiki/pages/metamodel/types-and-records.md — `RecordEvent::FieldCleared` carries the old value and the trait; the restore turns it into a `FieldChanged`, and `Record`/`Trait` refuse unknown keys when read.
  Wiki: also used wiki/pages/storage/README.md (events.record_id NULL for schema entries; item table)
  Wiki: also used .claude/rules/clean-code.md (rules 1, 11, 17)
  Wiki: missing type file format (keys `trait_keys`, `own_fields`, `[workflow]` with `transitions = [{from, to}]`) is not easy to find for building a hand test; I found it from the parse errors.
- 2026-10-11 Leader: merged into release/0.1; `scripts/check.sh` all groups pass.
