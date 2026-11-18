---
id: TSK-061
title: "CLI: conflicts and reserve, release, extend print times for people"
status: completed
requirement: REQ-003
release: 0.3
branch: task/TSK-061-time-display-reservations
depends_on: [TSK-060]
scope: [crates/cli/src/failure/conflict.rs, crates/cli/src/failure.rs, crates/cli/src/context.rs, crates/cli/src/failure/tests.rs, crates/cli/src/commands/reservations/**, crates/cli/tests/conflicts*.rs, crates/cli/tests/reservations*.rs, crates/acceptance/tests/** (only assertions on times in text output), wiki/pages/cli/reservations.md, wiki/pages/cli/errors/**]
wiki:
  - wiki/pages/testing/acceptance-0-3.md   # fixing time and zone in tests (ITIL_NOW, TZ as a POSIX rule)
  - wiki/pages/metamodel/fields-and-traits/exclusive-windows.md   # what a conflict is and which times it names
  - wiki/pages/cli/errors/README.md   # exit codes
rounds: { review: 1/3, defect: 0/3 }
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
- 2026-11-18 Leader: worker submission @ 6bb4d5e (on release/0.3 @ 8f35593): `Failure::for_people(&TimeWriter)`
  prints every conflict for people; JSON problems keep stored times. Wiki lines (worker):
  Wiki: must-read wiki/pages/cli/reservations.md — release prints `RSV-3 released; it ends at <end>` and extend `RSV-3 ends at <end>`, from the end value the command already holds; I format only those two lines
  Wiki: must-read wiki/pages/cli/errors/records.md — conflict lines and JSON objects are built in src/failure/conflict.rs, and the JSON `problems` carry the same lines (kept with the stored times)
  Wiki: must-read wiki/pages/cli/records/typed-times.md — the local zone comes from TZ (also a POSIX rule), else /etc/localtime, else UTC; tests set TZ to the Warsaw POSIX rule
  Wiki: also used wiki/pages/cli/records/times-for-people.md — `context.time_writer()`, `write` / `write_stored`; binary tests default to TZ=UTC0
  Wiki: updated wiki/pages/cli/errors/records.md — the conflict line in the people's form, `--utc`/`ITIL_UTC`, print_failure → Failure::for_people, JSON problems and conflicts kept stored
  Wiki: updated wiki/pages/cli/reservations.md — printed lines and conflicts give times for people; reservations_times.rs in Tests
- 2026-11-18 Leader: sent to the reviewer (round 1).
- 2026-11-18 Leader: review round 1 — PASS (merge with release/0.3 @ ebf08cd passes all groups; every conflict
  path prints for people). Question (1) confirmed: the Leader's dispatch note allowed `--utc` in acceptance tests that
  read text times (as in TSK-060). (2) times-for-people.md could point to conflicts → librarian. Wiki lines (reviewer):
  Wiki: must-read wiki/pages/cli/reservations.md — release prints `<key> released; it ends at <end>` and extend `<key> ends at <end>`; reserve prints only the key, so it has no time to format
  Wiki: must-read wiki/pages/cli/errors/records.md — a taken exclusive window exits 3 with one `... is held by <holder> from <start> until <end> (<key>)` line per record; JSON has `problems` and `conflicts`, built in src/failure/conflict.rs
  Wiki: must-read wiki/pages/cli/records/typed-times.md — the local zone comes from TZ (a POSIX rule works), else /etc/localtime, else UTC; I used the Warsaw POSIX rule for the probes
  Wiki: read wiki/pages/development/reviewing.md, wiki/pages/cli/records/times-for-people.md
  Wiki: also used .claude/rules/clean-code.md (file and function limits)
- 2026-11-18 Leader: merged into release/0.3 (9fe188a); `scripts/check.sh` all groups pass.
