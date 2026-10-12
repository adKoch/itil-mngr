---
id: TSK-026
title: "Storage: review follow-ups (restore and removal, pack import)"
status: completed
requirement: REQ-001
release: 0.1
branch: task/TSK-026-storage-review-follow-ups
depends_on: [TSK-021, TSK-022]
scope: [crates/storage/src/removal.rs, crates/storage/src/restore.rs, crates/storage/src/restore/**, crates/storage/src/pack_import.rs, crates/storage/src/lib.rs, crates/storage/tests/trait_removal.rs, crates/storage/tests/trait_restore.rs, crates/storage/tests/import.rs, wiki/pages/storage/persisting.md, wiki/pages/cli/packs.md]
wiki:
  - wiki/pages/storage/README.md   # storage rules, events table and event kinds
  - wiki/pages/storage/development.md   # practice from earlier storage reviews (transactions, tests)
  - wiki/pages/metamodel/fields-and-traits.md   # what trait removal and restore mean in the kernel
  - wiki/pages/testing/README.md   # storage integration tests on temporary files; timing tests
rounds: { review: 2/3, defect: 0/3 }
approved_by: owner (chat, 2026-10-11 — M3 plan "ok"; follow-ups within REQ-001)
---
## Must read
[worker, reviewer]
- wiki/pages/storage/persisting.md   # closest model and page the task edits: removal, restore and the event-order they rely on
- wiki/pages/cli/packs.md   # pack file format and import refusals; edited by this task

[tester]
- wiki/pages/storage/persisting.md   # expected removal, restore and event behaviour
- wiki/pages/cli/packs.md   # expected import refusals

## Goal
Trait removal and restore share their logic and stay correct and fast as data grows, and a pack import refuses a
key named twice in one file whatever the database holds (findings from the TSK-022 and TSK-021 reviews; REQ-001 §2.6,
§2.7).

## Acceptance criteria
```gherkin
Scenario: The event order restore relies on is guarded
  Given a trait removal
  Then a test fails if anything is logged between the cleared values and the removal entry

Scenario: Restore stays fast with many records
  Given a trait removed while 5,000 records held its values
  When it is restored
  Then every value comes back, in time that grows in proportion to the records, not their square

Scenario: A key twice in one file is refused
  Given a pack file naming one trait key twice, identical to a trait already stored
  When it is imported
  Then it is refused naming the key, and nothing is written

Scenario: Behaviour is otherwise unchanged
  Then every existing removal, restore and import test passes, and names say what functions do (clean-code rules 6,
    17)
```

## Constraints
- No schema change; storage still writes in one immediate transaction per change.
- Crate roots (`lib.rs`): only this task's own lines (ADR-012).

## Out of scope
- New commands or CLI output changes.

## Testing notes
- Storage integration tests on temporary database files.

## Release notes
- Faster trait restore on large databases; stricter pack import.

## Log
- 2026-10-12 Leader: created from the TSK-022 review (findings 1–3) and the TSK-021 review (findings 1, 3).
- 2026-10-12 Leader: dispatched on its branch @ be5d54b.
- 2026-10-12 Leader: worker submission @ ba94ef2. Wiki lines (worker):
  Wiki: must-read wiki/pages/storage/persisting.md — restore takes the run of `field_cleared` events right before the newest `trait_removed` entry as the removal's own, so nothing may be logged between them (the order the new test guards)
  Wiki: must-read wiki/pages/cli/packs.md — a key twice in the file is an `ImportConflict` and any conflict means nothing is written (now applied even when both copies match the stored trait)
  Wiki: read wiki/pages/storage/development.md, wiki/pages/testing/README.md
  Wiki: updated wiki/pages/storage/persisting.md (removal order and its guard test; restore reads records once per type, groups by id, is linear; shared `apply_and_log`; Imports bullet shortened to stay under 600 words)
  Wiki: updated wiki/pages/cli/packs.md (key twice refused whatever the database holds; storage test list)
  Wiki: missing timing tests in wiki/pages/testing/README.md: it describes no ratio-based timing test practice (fastest of N runs, comparing two sizes), though the task's wiki list points there for timing tests
- 2026-10-12 Leader: review round 1 — CHANGES REQUESTED: (blocking) the restore timing test is flaky (failed 1 in ~30
  runs at 7.2× against a 6× bound). Wiki lines (reviewer):
  Wiki: must-read wiki/pages/storage/persisting.md — restore takes the run of the key's `field_cleared` events right before the newest `trait_removed` entry as the removal's own, so nothing may be logged in between; that is the order I checked in removal.rs.
  Wiki: must-read wiki/pages/cli/packs.md — any conflict returns `ImportError::Conflicts` and nothing is written, with one `error:` line per conflict and exit code 1; I checked this through the binary.
  Wiki: read wiki/pages/testing/README.md (loop tests that can be flaky; it says nothing about timing tests)
  Wiki: missing timing tests: how to bound a timing or growth test so that noise does not fail the check run (note left in /home/adam/projects/itil-mngr/agents/reviewer/timing-test-flakiness.md)
- 2026-10-12 Leader: worker resubmission @ d5700b9 (on merge a4cc9bd of release/0.1). wiki/pages/testing/README.md
  edited outside scope (new "Timing tests" section filling the reviewer's gap): accepted. Wiki lines (worker):
  Wiki: must-read wiki/pages/storage/persisting.md — restore takes the run of `field_cleared` events right before the newest `trait_removed` entry as the removal's own (guarded by the removal-order test)
  Wiki: must-read wiki/pages/cli/packs.md — any conflict, including a key twice in the file, means nothing is written
  Wiki: updated wiki/pages/testing/README.md (new section "Timing tests": compare two sizes rather than a fixed time limit, leave twice the expected ratio, take the fastest of a few runs, let the sizes take turns; the 6-times bound failed about 1 run in 30). This fills the gap the reviewer marked [wiki: not covered].
- 2026-10-12 Leader: review round 2 — PASS. Wiki lines (reviewer):
  Wiki: must-read wiki/pages/storage/persisting.md — restore takes the run of the key's `field_cleared` events right before the newest `trait_removed` entry as the removal's own; that order is what the new removal test guards.
  Wiki: must-read wiki/pages/cli/packs.md — any import conflict returns `ImportError::Conflicts` and nothing is written; the key-twice refusal follows that.
  Wiki: read wiki/pages/testing/README.md (new Timing tests section: twice the expected ratio, fastest of a few runs, sizes taking turns)
- 2026-10-12 Leader: merged into release/0.1; `scripts/check.sh` all groups pass.
