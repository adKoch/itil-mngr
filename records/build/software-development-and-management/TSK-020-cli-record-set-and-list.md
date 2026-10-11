---
id: TSK-020
title: "CLI: several changes in one record set, record list from storage"
status: proposed
requirement: REQ-001
release: 0.1
branch: task/TSK-020-cli-record-set-and-list
depends_on: [TSK-017]
scope: [crates/cli/src/commands/records/**, crates/cli/tests/records*.rs, wiki/pages/cli/records.md]
wiki:
rounds: { review: 0/3, defect: 0/3 }
approved_by: owner (chat, 2026-10-11 — M3 plan "ok")
---
## Must read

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

## Out of scope
- New filters or output formats.

## Testing notes
- Binary tests on temporary database files.

## Release notes
- `itil record set` changes several fields at once, all or nothing.

## Log
- 2026-10-11 Leader: created; status proposed until TSK-017 merges.
