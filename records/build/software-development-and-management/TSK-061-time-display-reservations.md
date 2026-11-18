---
id: TSK-061
title: "CLI: conflicts and reserve, release, extend print times for people"
status: working
requirement: REQ-003
release: 0.3
branch: task/TSK-061-time-display-reservations
depends_on: [TSK-060]
scope: [crates/cli/src/failure/conflict.rs, crates/cli/src/failure.rs, crates/cli/src/context.rs, crates/cli/src/failure/tests.rs, crates/cli/src/commands/reservations/**, crates/cli/tests/conflicts*.rs, crates/cli/tests/reservations*.rs, crates/acceptance/tests/** (only assertions on times in text output), wiki/pages/cli/reservations.md, wiki/pages/cli/errors/**]
wiki:
  - wiki/pages/testing/acceptance-0-3.md   # fixing time and zone in tests (ITIL_NOW, TZ as a POSIX rule)
  - wiki/pages/metamodel/fields-and-traits/exclusive-windows.md   # what a conflict is and which times it names
  - wiki/pages/cli/errors/README.md   # exit codes
rounds: { review: 0/3, defect: 0/3 }
approved_by: owner (chat, 2026-11-18 — REQ-003 §6 "agree, do it")
---
## Must read
[worker, reviewer]
- wiki/pages/cli/reservations.md   # the closest model: the messages of reserve, release and extend, as TSK-055 built them
- wiki/pages/cli/errors/records.md   # the conflict refusal ("is held by ...") and exit code 3
- wiki/pages/cli/records/typed-times.md   # the zone and now of the context; TSK-060 adds the display on it (until then see the code of TSK-060)

## Goal
A conflict and the messages of `reserve`, `release` and `extend` print their times in the people's form, in local
time or with `--utc` in UTC, so "RES-1 is held by alice until 18.11.2026 14:30 (RSV-5)" reads as REQ-003 meant
(REQ-003 §6.2).

## Acceptance criteria
```gherkin
Scenario: Taken, for people
  Given RSV-5 holds RES-1 for alice from 2026-11-18T09:00:00Z to 13:30:00Z
  When another reserve of RES-1 overlaps it, in Europe/Warsaw
  Then stderr says "RES-1 is held by alice from 18.11.2026 10:00 until 18.11.2026 14:30 (RSV-5)", exit code 3

Scenario: Extend and release
  Then `extend` prints "RSV-5 ends at 18.11.2026 15:30" and `release` "RSV-5 released; it ends at <now in that form>"

Scenario: UTC and JSON
  Then with `--utc` the times end in " UTC", and `--json` gives the stored RFC 3339 values as before
```

## Constraints
- Uses the display of TSK-060; exit codes unchanged.

## Out of scope
- Record and status output (TSK-060).

## Testing notes
- Binary tests with TZ as a POSIX rule and ITIL_NOW.

## Release notes
- Conflicts and reservations print times as 18.11.2026 14:30.

## Log
- 2026-11-18 Leader: references set by the librarian @ 8faf941.
- 2026-11-18 Leader (from TSK-060): print a time with `context.time_writer()` then `.write(Timestamp)` or `.write_stored(&text)` (crate::context::TimeWriter; applies --utc, ITIL_UTC and the zone).
- 2026-11-18 Leader: dispatched to the worker (wave 7), branch from release/0.3 @ 110c37b.
- 2026-11-18 Leader: worker Exception (no code written): conflict lines are printed through Failure and
  Context::print_failure, outside scope, with no TimeWriter. Decision: option A — scope adds failure.rs and
  context.rs, limited to passing the TimeWriter through print_failure; JSON and exit codes unchanged.
