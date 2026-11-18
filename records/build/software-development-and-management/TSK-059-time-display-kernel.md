---
id: TSK-059
title: "Kernel: times written and read in the people's form DD.MM.YYYY HH:MM:SS"
status: completed
requirement: REQ-003
release: 0.3
branch: task/TSK-059-time-display-kernel
depends_on: []
scope: [crates/kernel/src/time_input.rs, crates/kernel/src/time_input/**, crates/kernel/src/time_display.rs, crates/kernel/src/time_display/**, crates/kernel/src/lib.rs, wiki/pages/metamodel/time-input.md, wiki/pages/metamodel/time-display.md, wiki/pages/metamodel/README.md, crates/cli/tests/records_filters_refusals.rs (one expected message)]
wiki:
  - wiki/pages/development/rust.md   # kernel code rules (module layout, tests, no new dependency)
  - wiki/pages/metamodel/types/record-edits.md   # how datetime values are stored and checked on a change
  - wiki/pages/metamodel/fields-and-traits/README.md   # the datetime field kind whose values are written
  - wiki/pages/development/reviewing.md   # what the reviewer checks
rounds: { review: 2/3, defect: 0/3 }
approved_by: owner (chat, 2026-11-18 — REQ-003 §6 "agree, do it")
---
## Must read
[worker, reviewer]
- wiki/pages/metamodel/time-input.md   # the closest model: the same kernel module family, a given now and zone, no clock; the forms read today stay read (page time-display.md is written by this task)
- wiki/pages/metamodel/development.md   # ADR-011 rule 3: what is written must be read back (the round-trip scenario)

## Goal
The kernel writes a stored time for people as `DD.MM.YYYY HH:MM:SS` in a given zone, leaving out zero seconds and,
at midnight, the whole time, or in UTC marked as such; and it reads that same form as typed input
(REQ-003 §6.1, §6.3, §6.4).

## Acceptance criteria
```gherkin
Scenario: Written for people
  Given the zone Europe/Warsaw
  Then 2026-11-18T13:30:15Z is "18.11.2026 14:30:15", 2026-11-18T13:30:00Z is "18.11.2026 14:30",
  2026-11-18T13:00:00Z is "18.11.2026 14:00" and 2026-11-17T23:00:00Z is "18.11.2026"

Scenario: In UTC
  Then 2026-11-18T13:30:00Z written in UTC is "18.11.2026 13:30 UTC", and 2026-11-18T00:00:00Z is "18.11.2026 UTC"

Scenario: No fractions
  Then 2026-11-18T13:30:15.320467147Z is "18.11.2026 14:30:15" in Europe/Warsaw

Scenario: Read back
  Given now is 2026-11-18 10:15 in Europe/Warsaw
  Then "18.11.2026 14:30" is 2026-11-18T13:30Z, "18.11.2026 14:30:15" is 13:30:15Z and "18.11.2026" is 2026-11-17T23:00Z;
  "31.02.2026" and "18.11.2026 25:00" are refused naming the forms that are read

Scenario: Round trip
  Then any whole-second time written in a zone and read back in that zone is the same instant
```

## Constraints
- No clock and no time zone lookup in the kernel (ADR-008): the zone is given.
- The forms read today (TSK-051) are read as before.
- `lib.rs`: only this task's own lines (ADR-012). No new dependency without the owner.

## Out of scope
- Where the CLI prints or reads these (TSK-060, TSK-061). Other date orders (MM/DD, YYYY-MM-DD without a time).

## Testing notes
- Kernel tests with the zone given; include a daylight-saving change day.

## Release notes
- Times print as 18.11.2026 14:30 and can be typed that way.

## Log
- 2026-11-18 Leader: references set by the librarian @ 8faf941.
- 2026-11-18 Leader: dispatched to the worker (wave 5), branch from release/0.3 @ 5a9103f.
- 2026-11-18 Leader: worker Exception @ af64e64: the refusal now lists the dotted form, which changes one expected
  message in cli records_filters_refusals.rs (outside scope). Decision: option 1 — scope adds that file, that
  message only. Accepted: in the hour repeated when clocks go back, the written form adds the offset
  ("25.10.2026 02:30 +01:00") so it reads back as the same instant. API: kernel::write_time(moment, &zone),
  kernel::write_time_utc(moment); read_time reads the dotted form.
- 2026-11-18 Leader: worker submission @ 89fd921 (rebased on release/0.3 @ 75537e8), all groups pass. Wiki lines:
  Wiki: must-read wiki/pages/metamodel/time-input.md — the zone is given (Warsaw from POSIX "CET-1CEST,M3.5.0,M10.5.0/3", no zone database); a time in the repeated hour reads as the first one, so the written form adds the offset there
  Wiki: must-read wiki/pages/metamodel/development.md — ADR-011: what is written must be read back, so read_time reads every written form, including the UTC and offset suffixes
  Wiki: also used wiki/pages/development/rust.md — function length check (20 lines; 30 for a test, which the CLI test edit hit), tests in `<module>/tests.rs`, no new dependency
  Wiki: created wiki/pages/metamodel/time-display.md
  Wiki: updated wiki/pages/metamodel/time-input.md, wiki/pages/metamodel/README.md
- 2026-11-18 Leader: sent to the reviewer (round 1).
- 2026-11-18 Leader: review round 1 — CHANGES REQUESTED: (1, blocking) a two-digit year is read as year 26
  (`--due 01.12.26` stored 0026-11-30). Decision: exactly four year digits, else refused; no century guessing.
  Non-blocking: (2) the refusal does not name the offset suffix; (3) the clock part is read leniently, undocumented.
  Merge with release/0.3 @ b25d676 passes. Sent back (round 2/3). Wiki lines (reviewer):
  Wiki: must-read wiki/pages/metamodel/time-input.md — the zone is given (tests build Warsaw from the POSIX rule, no zoneinfo), and a time that happens twice reads as the first one; that is why the offset suffix in the repeated hour is needed and correct
  Wiki: must-read wiki/pages/metamodel/development.md — ADR-011: a rule checked on one side is checked on the other; used for the round trip and for checking that every written form (UTC, offset, years before 1000) reads back
  Wiki: read wiki/pages/development/reviewing.md (merge-tree and the detached-worktree check of the merge result; wc -l on touched files), wiki/pages/cli/records/typed-times.md (still true: it points to time-input.md for the forms read), wiki/pages/cli/errors/records.md (quotes the refusal only up to "…", still true)
  Wiki: missing — what the dotted reader takes beyond the strict form (years with fewer or more digits, one-digit day or month, a lenient clock part); written to /home/adam/projects/itil-mngr/agents/reviewer/dotted-time-probes.md for the librarian
- 2026-11-18 Leader: worker submission round 2 @ 199fcd8 (branch rebased): a year must be four digits; the refusal
  names the offset suffix; the lenient clock part is documented. Wiki lines (worker):
  Wiki: must-read wiki/pages/metamodel/time-input.md — "Anything else is refused": the new year check keeps that sentence true, and the page now names the year and clock rules
  Wiki: must-read wiki/pages/metamodel/development.md — ADR-011: what is written must be read back; four-digit years such as 0099 are still read, so the round trip holds
  Wiki: updated wiki/pages/metamodel/time-input.md
- 2026-11-18 Leader: sent to the reviewer (round 2).
- 2026-11-18 Leader: review round 2 — PASS (merge with release/0.3 @ 469b211 passes all groups). Notes: a year
  before 0 is written but not read back (accepted: only an exact ISO time can store one); two private functions
  share the name day_named. Wiki lines (reviewer):
  Wiki: must-read wiki/pages/metamodel/time-input.md — "Anything else is refused": I checked it against the new year rule and the clock leniency the page now lists; it holds for every input I tried
  Wiki: must-read wiki/pages/metamodel/development.md — ADR-011, what is written is read back: checked for years 0000 and 0099 (they still read back), and for years before 0 (note 1)
  Wiki: read wiki/pages/development/reviewing.md (merge check in a detached worktree)
  Wiki: missing — notes added to /home/adam/projects/itil-mngr/agents/reviewer/dotted-time-probes.md (the year rule's edges; `--due=-…` is needed to pass a negative ISO year past clap)
- 2026-11-18 Leader: merged into release/0.3 (1ca6b21); `scripts/check.sh` all groups pass.
