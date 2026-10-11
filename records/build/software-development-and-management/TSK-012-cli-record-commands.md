---
id: TSK-012
title: "CLI: record commands and history"
status: submitted
requirement: REQ-001
release: 0.1
branch: task/TSK-012-record-commands
depends_on: [TSK-007, TSK-009]
scope: [crates/cli/src/commands/records/**, crates/cli/tests/records*.rs, wiki/pages/cli/records.md]
wiki:
rounds: { review: 0/3, defect: 0/3 }
approved_by: owner (chat, 2026-10-11 — M2 scope "3. ok")
---
## Must read

## Goal
Records are created, changed, moved through their workflow, listed and traced from the command line — the daily
work of the tool (REQ-001 §2.4, §2.6, §2.8).

## Acceptance criteria
```gherkin
Scenario: A record is created
  Given the type "change"
  When `itil record create change --title "Upgrade DB" --set change_type=normal` runs
  Then it prints the key "CHG-1"; with --json, an object with the id, the key and the record

Scenario: Field changes are checked
  When `itil record set CHG-1 --set planned_end=2026-11-02T09:00Z` makes planned_end earlier than planned_start
  Then the exit code is 1, every problem is listed, and the record is unchanged
  And a valid change is saved

Scenario: Moving through the workflow
  When `itil record move CHG-1 authorize` runs without the backout_plan that state requires
  Then it is refused naming backout_plan; with it set, the move is saved

Scenario: Records are listed with filters
  Given records of several types and states
  Then `itil record list --type change --state assess` and `--trait planned_window` show only the matching ones,
    and --json gives the same as a JSON array

Scenario: A record's history
  When `itil record history CHG-1` runs
  Then its events are printed in order with their times and old and new values; with --json, as an array
```

## Constraints
- A record is named by its key or its id (ADR-010). `--set name=value` reads the value by the field's kind (number,
  bool, datetime, list …); the kernel validates.
- Only this command group's module and test files change (TSK-009's layout).
- Tests run the binary against temporary database files.

## Out of scope
- Relations (TSK-013), comments, undo.

## Testing notes
- Binary tests; types and traits set up through the storage crate in the test, or with the trait and type commands
  once TSK-010 and TSK-011 have merged.

## Release notes
- `itil record create|show|set|move|list|history` do the daily work.

## Log
- 2026-10-11 Leader: created from REQ-001 §2.4, §2.6, §2.8.
