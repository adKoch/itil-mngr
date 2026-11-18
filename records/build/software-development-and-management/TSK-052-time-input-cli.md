---
id: TSK-052
title: "CLI: relative times wherever a time is typed"
status: submitted
requirement: REQ-003
release: 0.3
branch: task/TSK-052-time-input-cli
depends_on: [TSK-051]
scope: [crates/cli/src/commands/records/values.rs, crates/cli/src/commands/records/values/**, crates/cli/src/commands/records/builtin_options.rs, crates/cli/src/commands/records/list.rs, crates/cli/src/commands/records/list/**, crates/cli/src/context.rs, crates/cli/tests/records_times*.rs, crates/cli/tests/support/**, wiki/pages/cli/**]
wiki:
rounds: { review: 0/3, defect: 0/3 }
approved_by: owner (chat, 2026-11-18 — REQ-003 "Approved")
---
## Must read

## Goal
Every place the CLI takes a date and time — a datetime field in `--set`, `--due`, `--due-before`, `--where`
comparisons on datetimes — accepts the forms of TSK-051, read in local time and stored as UTC (REQ-003 §2.2).

## Acceptance criteria
```gherkin
Scenario: A field set relative to now
  When `itil record create change --set planned_start="tomorrow 09:00" --set planned_end=+1d`
  Then the record stores both as exact UTC times, and `record show` prints them as such

Scenario: Due and filters
  When `--due +2h` is given, and `record list --where "planned_start<today 18:00"` runs
  Then the due is two hours from the command, and the list compares against today 18:00 local time

Scenario: Unreadable times are usage errors
  When `--set planned_start=soon`
  Then exit code 2, naming the field, the input and the forms that are read

Scenario: Exact times as before
  Then every ISO 8601 time accepted in 0.2 is accepted and stored the same
```

## Constraints
- Stored values are never relative. Text fields are not touched, only datetime ones.
- Tests can give the current time and time zone; they do not depend on the wall clock with tight margins.
- Tests use temporary database files, never the default one.

## Out of scope
- New commands (TSK-055). Relative times inside view files (already in 0.2).

## Testing notes
- Binary tests through `itil`; the time and zone the command sees can be fixed for a test.

## Release notes
- `--set`, `--due` and `--where` take now, +2h, today 14:00 or tomorrow for times.

## Log
