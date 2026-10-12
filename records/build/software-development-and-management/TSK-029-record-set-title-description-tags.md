---
id: TSK-029
title: "Records: change title, description and tags after create"
status: completed
requirement: REQ-001
release: 0.1
branch: task/TSK-029-record-set-title-description-tags
depends_on: []
scope: [crates/storage/src/record_table.rs, crates/kernel/src/records.rs, crates/kernel/src/records/**, crates/kernel/src/lib.rs, crates/storage/src/record_changes.rs, crates/storage/src/lib.rs, crates/storage/tests/records_*.rs, crates/cli/src/commands/records/**, crates/cli/tests/records*.rs, wiki/pages/metamodel/types-and-records.md, wiki/pages/storage/persisting/records.md, wiki/pages/cli/records.md]
wiki:
  - wiki/pages/architecture/README.md   # kernel, storage and cli dependency rules for code placed in all three
  - wiki/pages/storage/README.md   # the method shape: one immediate transaction, events in it
rounds: { review: 2/3, defect: 0/3 }
approved_by: owner (chat, 2026-10-12 — "4a")
---
## Must read

[worker, reviewer]
- wiki/pages/cli/records.md   # closest model: `record set` and its all-or-nothing change, to gain title, description, tags
- wiki/pages/storage/persisting/records.md   # `change_fields`: the kernel applies, storage saves events in one transaction
- wiki/pages/metamodel/types-and-records.md   # Record, RecordEvent and `FieldChanged`: new events and their serde
- wiki/pages/metamodel/development.md   # ADR-011: unknown keys refused, write/read symmetry for stored events

[tester]
- wiki/pages/cli/records.md   # what `record set` and `history` print, exit codes and `--json`
- wiki/pages/testing/acceptance.md   # how the black-box CLI tests run the binary

## Goal
A record's title, description and tags can be changed after it is created, checked and logged like any other change
(REQ-001 §2.4 "update"; found in final testing).

## Acceptance criteria
```gherkin
Scenario: Title and description change
  When `itil record set CHG-1 --title "New" --description "Text"` runs
  Then the record shows both, and its history has each change with old and new value

Scenario: Tags are added and removed
  When `itil record set CHG-1 --tag urgent --untag old` runs
  Then the record's tags gain urgent and lose old, and the history shows it

Scenario: A blank title is refused
  When `--title ""` or a blank title is given
  Then it is refused with exit code 1 naming title, and nothing changes

Scenario: All or nothing with field changes
  When one `set` changes the title and a field, and the field change is refused
  Then nothing is saved and every problem is listed

Scenario: Kept and readable
  When the database is opened again
  Then the changes read back, and `--json` shows them in the record and in its history
```

## Constraints
- The kernel validates and returns the events; storage saves them with the change in one transaction (ADR-008).
- Stored events refuse unknown keys and read back what was written (ADR-011).
- Crate roots (`lib.rs`): only this task's own lines (ADR-012).

## Out of scope
- Changing a record's type or key.

## Testing notes
- Kernel unit tests, storage integration tests, binary tests on temporary database files.

## Release notes
- `itil record set` changes a record's title, description and tags.

## Log
- 2026-10-12 Leader: created from final testing checkpoint 1 and the owner's decision 4a.
- 2026-10-12 Leader: referenced (librarian @ 9b037e4); dispatched on its branch.
- 2026-10-12 Leader: worker Exception (WIP @ 309103d): `record_table::update` saves only state, fields and the time.
  Decision: option 1, crates/storage/src/record_table.rs added to scope. Also decided (within REQ-001): an empty or
  blank tag is refused, on create and on set. Wiki lines (worker):
  Wiki: must-read wiki/pages/cli/records.md — `record set` saves all its changes as one change, checked once, and a refusal lists every problem under SET_REFUSED. I extended that to title, description and tags.
  Wiki: must-read wiki/pages/storage/persisting/records.md — `change_fields` lets the kernel apply the edits and storage saves the record and its events in one transaction. `change_record` follows the same pattern.
  Wiki: must-read wiki/pages/metamodel/types-and-records.md — the title is checked only on create, so that records saved with a blank title stay editable. I kept this by checking only a title an edit gives.
  Wiki: must-read wiki/pages/metamodel/development.md — ADR-011: stored events refuse unknown keys and read back what was written. The new events derive deny_unknown_fields and a round-trip test covers them.
  Wiki: updated wiki/pages/cli/records.md, wiki/pages/storage/persisting/records.md, wiki/pages/metamodel/types-and-records.md
  Wiki: missing nothing found that says `record_table::update` limits which columns events can change. I added that fact to wiki/pages/storage/persisting/records.md; it becomes true once the fix lands.
- 2026-10-12 Leader: worker submission @ d9f98ac (replaces WIP 309103d). Wiki lines (worker):
  Wiki: must-read wiki/pages/cli/records.md — `record set` saves all its changes as one change, checked once, and a refusal lists every problem under SET_REFUSED. The title, description and tag options follow the same path.
  Wiki: must-read wiki/pages/storage/persisting/records.md — the kernel applies the edits and storage saves the record and its events in one transaction. `change_record` is built the same way as `change_fields`.
  Wiki: must-read wiki/pages/metamodel/types-and-records.md — the title is checked only where it is given, so a record saved with a blank title stays editable. Blank tags are checked the same way.
  Wiki: must-read wiki/pages/metamodel/development.md — ADR-011: stored events refuse unknown keys and read back what was written. The new events use deny_unknown_fields, and a round-trip plus unknown-key test covers them.
  Wiki: also used wiki/pages/storage/README.md, wiki/pages/architecture/README.md
  Wiki: updated wiki/pages/cli/records.md — set options, title and tag refusals, how history shows events other than field changes, JSON `kind`
  Wiki: updated wiki/pages/storage/persisting/records.md — `change_record` is the atomic path for several edits; `record_table::update` writes every column an event can change. Also fixed an old error: a no-op `--clear` prints `CHG-1 unchanged`.
  Wiki: updated wiki/pages/metamodel/types-and-records.md — RecordEdit and the new events, how tags work (each held once, blank refused), and where the title and tag rules live (`records/base_rules.rs`)
- 2026-10-12 Leader: review round 1 — CHANGES REQUESTED: (blocking) the wiki says each tag is held once, but create
  keeps a repeated `--tag`. Leader decision: a record holds each tag once everywhere, so create keeps one copy of a
  repeated tag (the page stays as written). Wiki lines (reviewer):
  Wiki: must-read wiki/pages/cli/records.md — `record set` is all-or-nothing under the heading `the changes cannot be made`, and a set that changes nothing prints `CHG-1 unchanged`; both checked by hand
  Wiki: must-read wiki/pages/storage/persisting/records.md — the kernel applies the edits and storage saves the record with one event per changed edit in one transaction; checked in `Database::change_record`
  Wiki: must-read wiki/pages/metamodel/types-and-records.md — the title is checked only where given, never in `problems`, so a record saved with a blank title is not locked; kept in base_rules.rs
  Wiki: must-read wiki/pages/metamodel/development.md — ADR-011: stored events refuse unknown keys and read back as written; checked in event.rs and in the base_edits test
  Wiki: read wiki/pages/development/reviewing.md, wiki/pages/storage/persisting/removal.md (restore uses the `field_cleared` run before the removal entry, so the new events do not affect it)
  Wiki: missing — that `record create` keeps a repeated `--tag` (saved as agents/reviewer/record-tags-duplicates.md)
- 2026-10-12 Leader: worker resubmission @ d72872b (on merge ae942f2 of release/0.1 with TSK-028). Wiki lines (worker):
  Wiki: must-read wiki/pages/cli/records.md — `record set` saves all its changes as one change, checked once, and a refusal lists every problem under SET_REFUSED; the title, description and tag options follow the same path
  Wiki: must-read wiki/pages/storage/persisting/records.md — the kernel applies the edits and storage saves the record and its events in one transaction; `change_record` is built the same way as `change_fields`
  Wiki: must-read wiki/pages/metamodel/types-and-records.md — the title is checked only where it is given, so a record saved with a blank title stays editable; blank tags and the once-per-tag rule follow the same principle (nothing is checked on read)
  Wiki: must-read wiki/pages/metamodel/development.md — ADR-011: stored events refuse unknown keys and read back what was written; the new events use deny_unknown_fields and a round-trip test covers them
  Wiki: updated wiki/pages/cli/records.md — the `set` synopsis no longer suggests that the whole group of options repeats
- 2026-10-12 Leader: review round 2 — PASS. Wiki lines (reviewer):
  Wiki: must-read wiki/pages/cli/records.md — `record set` synopsis and its all-or-nothing refusal under `the changes cannot be made`; checked again
  Wiki: must-read wiki/pages/storage/persisting/records.md — one transaction saves the record and its events, and `record_table::update` writes every column an event can change, tags included
  Wiki: must-read wiki/pages/metamodel/types-and-records.md — "Tags … each held once" now matches create and `Tagged`
  Wiki: must-read wiki/pages/metamodel/development.md — ADR-011: the new events refuse unknown keys and read back as written; unchanged since round 1
  Wiki: read wiki/pages/development/reviewing.md (merge check and checking a merged branch)
  Wiki: missing — the dev shell has no `sqlite3` for faking legacy rows (noted in agents/reviewer/record-tags-duplicates.md)
- 2026-10-12 Leader: merged into release/0.1; `scripts/check.sh` all groups pass.
