---
id: TSK-020
title: "CLI: several changes in one record set, record list from storage"
status: completed
requirement: REQ-001
release: 0.1
branch: task/TSK-020-cli-record-set-and-list
depends_on: [TSK-017]
scope: [crates/cli/src/commands/records/**, crates/cli/tests/records*.rs, wiki/pages/cli/records.md]
wiki:
  - wiki/pages/cli/README.md   # global options, errors and exit codes
  - wiki/pages/metamodel/types-and-records.md   # required_on and events a set produces
  - wiki/pages/storage/README.md   # the schema the listing reads
  - wiki/pages/architecture/README.md   # cli never validates; it calls the kernel and storage
rounds: { review: 1/3, defect: 0/3 }
approved_by: owner (chat, 2026-10-11 — M3 plan "ok")
---
## Must read
[worker, reviewer]
- wiki/pages/cli/records.md   # closest model and the page this task changes: --set/--clear reading, listing, output
- wiki/pages/cli/commands.md   # layout of a command group, its tests, Failure cases
- wiki/pages/storage/persisting.md   # the new storage calls from TSK-017 (several changes, listing)

[tester]
- wiki/pages/cli/records.md   # what set and list do
- wiki/pages/testing/README.md   # binary tests on temporary databases

## Goal
`itil record set` takes several `--set` and `--clear` again, all or nothing, and `itil record list` reads the
listing from storage (REQ-001 §2.4; uses TSK-017).

## Acceptance criteria
```gherkin
Scenario: Changes valid only together
  Given CHG-1 with planned_start 09:00 and planned_end 10:00
  When `itil record set CHG-1 --set planned_end=…08:30 --set planned_start=…08:00` runs
  Then it is saved

Scenario: A refused set changes nothing
  When a set has an unreadable value, a value the kernel refuses and an unknown field
  Then the exit code is 1, every problem is listed, and the record and its history are unchanged

Scenario: Listing is unchanged for the user and fast
  Then `itil record list` with its filters gives the same output as before
  And a database with 1,000 records lists in under a second

Scenario: Clearing is checked
  When `--clear` names a field the record cannot have
  Then it is refused with exit code 1 naming the field
```

## Constraints
- Only this command group's module and test files change.
- The number of changes in one `set` is bounded (input bounded in size and count). A set that changes nothing says
  so instead of "updated" (TSK-017: no-op edits log no event).

## Out of scope
- New filters or output formats.

## Testing notes
- Binary tests on temporary database files.

## Release notes
- `itil record set` changes several fields at once, all or nothing.

## Log
- 2026-10-11 Leader: created; status proposed until TSK-017 merges.
- 2026-10-11 Leader: TSK-017 merged (storage `change_fields`, `records_of_type`, `all_records`; no-op edits log nothing); constraints added from its review. Ready for dispatch.
- 2026-10-11 Leader: dispatched on its branch @ 0ba4d8d.
- 2026-10-11 Leader: worker submission @ 0812f69 (storage/persisting.md corrected outside scope under ADR-012). Wiki lines (worker):
  Wiki: must-read wiki/pages/cli/records.md — a name no field has is passed on as text so the kernel refuses it as unknown; the combined refusal relies on that for the unknown field.
  Wiki: must-read wiki/pages/cli/commands.md — input refused before storage is `Failure::rejected(message, problems)`, one `error:` line per problem; used for the combined unreadable and kernel problems and for the count bounds.
  Wiki: must-read wiki/pages/storage/persisting.md — `change_fields` checks the record once and returns only the events of changed values; an empty list drives "unchanged".
  Wiki: updated wiki/pages/cli/records.md (set: several changes, bounds, combined refusal, "unchanged"; list: records_of_type)
  Wiki: updated wiki/pages/storage/persisting.md (removed the forward reference to TSK-020; outside scope, ADR-012)
- 2026-10-11 Leader: review round 1 — PASS. Non-blocking left for a follow-up before the RC: a `--set` and a `--clear`
  of the same field in one command (sets always go first; clear-then-set ends cleared); two different refusal
  headings for the same kind of refusal; the 1 s timing test may be flaky on a slow machine. Wiki lines (reviewer):
  Wiki: must-read wiki/pages/cli/records.md — set reads values per field kind and passes unknown fields as text for the kernel to refuse; a refused change lists every problem (exit 1) and saves nothing
  Wiki: must-read wiki/pages/cli/commands.md — input refused before storage is `Failure::rejected(message, problems)`: exit code 1, one `error:` line per problem
  Wiki: must-read wiki/pages/storage/persisting.md — `change_fields` applies edits in order, checks the resulting record once and returns only the events of edits that changed a value; `records_of_type` lists in key order in one query
  Wiki: also used wiki/pages/architecture/README.md, .claude/rules/clean-code.md
- 2026-10-11 Leader: merged into release/0.1; `scripts/check.sh` all groups pass.
