---
id: TSK-012
title: "CLI: record commands and history"
status: completed
requirement: REQ-001
release: 0.1
branch: task/TSK-012-record-commands
depends_on: [TSK-007, TSK-009]
scope: [crates/cli/src/commands/records/**, crates/cli/tests/records*.rs, wiki/pages/cli/records.md]
wiki:
  - wiki/pages/metamodel/development.md   # checks on write and on read; unknown keys refused (ADR-011)
  - wiki/pages/storage/development.md   # a record change that passes on write but fails on load; testing storage
  - wiki/pages/development/rust.md   # binary tests in crates/cli/tests/, style limits
  - wiki/pages/glossary/metamodel.md   # terms: record, key, event log, workflow, required_on
rounds: { review: 2/3, defect: 0/3 }
approved_by: owner (chat, 2026-10-11 — M2 scope "3. ok")
---
## Must read
[worker, reviewer]
- wiki/pages/metamodel/types-and-records.md   # closest model: records, workflow moves, required_on, events
- wiki/pages/storage/README.md   # create_record, change_field, move_record, record, events_of; ids and keys (ADR-004, ADR-010)
- wiki/pages/metamodel/fields-and-traits.md   # field kinds: how --set reads a value by kind
- wiki/pages/architecture/README.md   # the cli reads the clock, passes times in, never validates (ADR-008)

[tester]
- wiki/pages/testing/README.md   # binary and acceptance layers, temporary databases
- wiki/pages/metamodel/types-and-records.md   # workflow and required_on behaviour to observe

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
- 2026-10-11 Leader: dispatched; also allowed: drop `record` from crates/cli/tests/command_groups.rs, the page's index line in wiki/pages/cli/README.md, cli dependency lines (Cargo.toml, crates/cli/Cargo.toml, Cargo.lock) for approved crates.
- 2026-10-11 Leader: work interrupted by the quota stop and resumed; worker merged release/0.1 into the branch.
- 2026-10-11 Leader: worker submission @ 06601da (on 43c9c63 and merge 18a2fb7; scope kept). Wiki lines (worker):
  Wiki: must-read wiki/pages/metamodel/types-and-records.md — required_on is checked on the whole record a change leaves behind, so a move to authorize is refused naming backout_plan
  Wiki: must-read wiki/pages/storage/README.md — change_field, move_record, record and events_of take a key or an id and refuse an unknown one with UnknownRecord; create_record takes the type, a draft and the time
  Wiki: must-read wiki/pages/metamodel/fields-and-traits.md — field kinds (number, bool, datetime as RFC 3339 text, list of an item kind) decide how --set reads a value
  Wiki: must-read wiki/pages/architecture/README.md — the cli reads the clock (context.now()), passes it in, and never validates
  Wiki: read wiki/pages/cli/README.md, wiki/pages/cli/commands.md, wiki/pages/cli/types.md, wiki/pages/metamodel/development.md, wiki/pages/storage/development.md, wiki/pages/development/rust.md
  Wiki: created wiki/pages/cli/records.md
  Wiki: updated wiki/pages/cli/README.md (commands line and index line)
- 2026-10-11 Leader: review round 1 — CHANGES REQUESTED: (blocking) a multi-change `set` refused part-way leaves
  earlier changes saved, lists only the first problem and depends on order. Leader decision: option (a), refuse more
  than one change per `set` (within scope; storage is changing in TSK-013). Follow-ups for a later task: atomic
  multi-field change and storage `list_records` (findings 1b, 5); `--clear` of an unknown or empty field writes an
  event (finding 3, kernel). Finding 6 (architecture README "commands come later") → librarian batch. Wiki lines
  (reviewer):
  Wiki: must-read wiki/pages/metamodel/types-and-records.md — `change_field` checks the whole record it would leave behind and returns a `FieldChanged` event with old and new values. That is why one edit at a time cannot express a pair of changes that are valid only together (finding 1).
  Wiki: must-read wiki/pages/storage/README.md — `change_field`, `move_record`, `record` and `events_of` take the key or the id; each change is one immediate transaction, and a refusal rolls back. Used for finding 1 and the gap-free numbering behind list.rs.
  Wiki: must-read wiki/pages/metamodel/fields-and-traits.md — a JSON null counts as no value, and `min`/`max` apply to number fields. I used this to check values.rs's reading by kind and the `risk` max refusal.
  Wiki: must-read wiki/pages/architecture/README.md — the cli passes times in and never validates. values.rs only parses by kind and leaves the checks to the kernel. The page's "commands come later" line is now stale (finding 6).
  Wiki: also used wiki/pages/cli/types.md, wiki/pages/cli/traits.md (file formats for my own setup), .claude/rules/clean-code.md
  Wiki: missing — a storage note that several field changes need one call and one transaction to be atomic (written to /home/adam/projects/itil-mngr/agents/reviewer/multi-field-set-atomicity.md for the librarian)
- 2026-10-11 Leader: worker resubmission @ 6cb06a0 (one change per `set`; finding 4 left as is). Wiki lines (worker):
  Wiki: updated wiki/pages/cli/records.md
- 2026-10-11 Leader: review round 2 — PASS, no new findings. Wiki lines (reviewer):
  Wiki: must-read wiki/pages/metamodel/types-and-records.md — `change_field` checks the whole record it would leave behind. So with one edit per command, a refusal leaves the record unchanged, as the criterion requires.
  Wiki: must-read wiki/pages/storage/README.md — each `change_field` is one immediate transaction and a refusal rolls back. I relied on this to confirm that the single-change `set` is all-or-nothing.
  Wiki: must-read wiki/pages/metamodel/fields-and-traits.md — `min`/`max` apply to number fields. I re-checked that the kernel still refuses `risk` above max and the cli refuses an unreadable number.
  Wiki: must-read wiki/pages/architecture/README.md — the cli never validates. The new count check is about command usage, not record validation; the kernel still decides on the value.
  Wiki: also used wiki/pages/cli/types.md, wiki/pages/cli/traits.md (file formats for my setup)
  Wiki: missing — several field changes need one storage call to be atomic. My note is in /home/adam/projects/itil-mngr/agents/reviewer/multi-field-set-atomicity.md, now with the round 2 outcome added, for the librarian.
- 2026-10-11 Leader: merge with TSK-013 resolved (d18daf3) but lint fails (`Failure::NotBuilt` unused once every group
  is built); it reaches release/0.1 together with TSK-015, whose branch starts at d18daf3.
- 2026-10-11 Leader: merged into release/0.1 with TSK-015; `scripts/check.sh` all groups pass.
