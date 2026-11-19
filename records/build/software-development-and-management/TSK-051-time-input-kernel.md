---
id: TSK-051
title: "Kernel: read relative times and durations people type"
status: completed
requirement: REQ-003
release: 0.3
branch: task/TSK-051-time-input-kernel
depends_on: []
scope: [crates/kernel/src/time_input.rs, crates/kernel/src/time_input/**, crates/kernel/src/lib.rs, wiki/pages/metamodel/**]
wiki:
  - wiki/pages/storage/query/README.md   # the `{"now": "-24h"}` form in a query and how datetimes compare
  - wiki/pages/cli/find/view-files.md   # the relative forms views already accept
  - wiki/pages/metamodel/development.md   # kernel rules: a rule on read is also checked on write
  - wiki/pages/metamodel/fields-and-traits/README.md   # how datetimes are read today (RFC 3339 with jiff)
rounds: { review: 2/3, defect: 0/3 }
approved_by: owner (chat, 2026-11-18 — REQ-003 "Approved")
---
## Must read
[worker, reviewer]
- wiki/pages/storage/query/view-running.md   # closest model: times relative to now resolved from a `now` the caller gives (`query/relative.rs`); offsets must agree with it
- wiki/pages/architecture/README.md   # ADR-008: the kernel reads no clock and no time zone; both are given

## Goal
The kernel turns what a person types for a time (`now`, `+2h`, `-30m`, `+1d`, `today`, `tomorrow 09:00`,
ISO 8601) and for a length (`2h`, `90m`) into an exact UTC time or duration, given the current time and the
local time zone (REQ-003 §2.2).

## Acceptance criteria
```gherkin
Scenario: Relative times
  Given now is 2026-11-18 10:15 in Europe/Warsaw
  Then "now" is 2026-11-18T09:15Z, "+2h" is 11:15Z, "-30m" is 08:45Z and "+1d" is 2026-11-19T09:15Z

Scenario: Days with a time of day
  Given now is 2026-11-18 10:15 in Europe/Warsaw
  Then "today 14:00" is 2026-11-18T13:00Z, "tomorrow" is 2026-11-18T23:00Z and "tomorrow 09:00" is 2026-11-19T08:00Z

Scenario: Exact times
  Then "2026-11-20T08:00Z" and "2026-11-20T09:00+01:00" are both 2026-11-20T08:00Z

Scenario: Durations
  Then "2h" is two hours, "90m" ninety minutes and "1d" twenty-four hours

Scenario: Unreadable input
  When the input is "soon", "+2x" or "25:00"
  Then it is refused, naming the input and the forms that are read
```

## Constraints
- No clock and no time zone lookup from the system in the kernel (ADR-008): both are given.
- Offsets agree with the relative times views already use (`h`, `d`, `m`, `s`; no months or years).
- `lib.rs`: only this task's own lines (ADR-012). No new dependency without the owner.

## Out of scope
- Where the CLI accepts these forms (TSK-052). Weekday names, "next week", months and years.

## Testing notes
- Kernel tests with now and the time zone given; include a daylight-saving change day.

## Release notes
- Times can be typed as now, +2h, today 14:00, tomorrow, or ISO 8601.

## Log
- 2026-11-18 Leader: references set by the librarian @ 555ca9e.
- 2026-11-18 Leader: dispatched to the worker (wave 1), branch from release/0.3 @ 8cf0355.
- 2026-11-18 Leader: worker submission @ fa4e21b (on release/0.3 @ 19f3d2c). Note for TSK-052: jiff is built
  without system time zone support, so the CLI must find the local zone some other way. Wiki lines (worker):
  Wiki: must-read wiki/pages/storage/query/view-running.md — `{"now": ...}` is a jiff span, friendly or ISO 8601, with a day counted as 24 hours; months and years are not read. `offset_of` reads offsets the same way.
  Wiki: must-read wiki/pages/architecture/README.md — jiff is built with `default-features = false` (no system time zone or zoneinfo), so the TimeZone is passed in, and tests build it from a POSIX rule.
  Wiki: read wiki/pages/metamodel/development.md, wiki/pages/metamodel/fields-and-traits/README.md, wiki/guidelines.md
  Wiki: created wiki/pages/metamodel/time-input.md
  Wiki: updated wiki/pages/metamodel/README.md (index line for time-input.md)
- 2026-11-18 Leader: sent to the reviewer (round 1).
- 2026-11-18 Leader: review round 1 — CHANGES REQUESTED: (1, blocking) a time with a bracketed zone name
  (`2026-11-20T09:00[America/New_York]`) is read in the local zone without an error. Non-blocking: (2) offset
  conversion repeated from query/relative.rs → follow-up; (3) `today 14` and friendly spans read but not documented;
  (4) all checks pass at fa4e21b. Sent back to the worker (round 2/3). Wiki lines (reviewer):
  Wiki: must-read wiki/pages/storage/query/view-running.md — `{"now": "-24h"}` is a jiff span, friendly or ISO 8601, with a day counted as 24 hours and no months or years. `offset_of` reads it the same way (`+1mo`/`P1M` are refused, and `+1d` across fall-back is exactly 24 h).
  Wiki: must-read wiki/pages/architecture/README.md — the kernel reads no clock and no time zone; jiff is built `default-features = false, features = ["std"]`. The code takes `now` and `zone` from `LocalNow` and adds no features.
  Wiki: read wiki/pages/development/reviewing.md, wiki/pages/metamodel/development.md, wiki/guidelines.md, .claude/rules/clean-code.md
  Wiki: missing — jiff's `civil::DateTime` parser drops RFC 9557 `[zone]` annotations, so a fallback from `Timestamp` to a local datetime misreads them (note left in agents/reviewer/jiff-parsing-probes.md)
- 2026-11-18 Leader: worker submission round 2 @ 895f7e6 (read from the worker's file; the hand-back was refused):
  a time naming a zone (`[...]`) is refused; `today 14` tested; friendly spans documented. Wiki lines (worker):
  Wiki: must-read wiki/pages/storage/query/view-running.md — `{"now": ...}` is a jiff span, friendly or ISO 8601, with a day counted as 24 hours; months and years are not read. `offset_of` reads offsets the same way.
  Wiki: must-read wiki/pages/architecture/README.md — jiff is built without its zone database features, so the caller passes the time zone in; this is also why a time naming a zone is refused rather than honoured.
  Wiki: updated wiki/pages/metamodel/time-input.md — why a time naming a zone is refused, the bare hour after today or tomorrow, and the extra friendly span forms
- 2026-11-18 Leader: sent to the reviewer (round 2).
- 2026-11-18 Leader: review round 2 — PASS (checks pass on the merge with release/0.3 @ 13ebfb9). Wiki lines (reviewer):
  Wiki: must-read wiki/pages/storage/query/view-running.md — `{"now": ...}` is a jiff span with a day counted as 24 hours, and months and years are not read. `offset_of` reads the same way, and the changed page still says so.
  Wiki: must-read wiki/pages/architecture/README.md — the kernel reads no clock and no time zone, and jiff is built without zone-database features. So the kernel can't resolve a `[zone]` name, and refusing it is correct.
  Wiki: read wiki/pages/development/reviewing.md (how to check a merge on a moved release branch), wiki/pages/metamodel/time-input.md
  Wiki: missing — jiff's `civil::DateTime` parser drops RFC 9557 annotations (a note for the librarian is in /home/adam/projects/itil-mngr/agents/reviewer/jiff-parsing-probes.md)
- 2026-11-18 Leader: merged into release/0.3 (72aa4d1); `scripts/check.sh` all groups pass.
