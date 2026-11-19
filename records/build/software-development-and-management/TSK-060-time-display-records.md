---
id: TSK-060
title: "CLI: records, lists, history and status print times for people; --utc"
status: completed
requirement: REQ-003
release: 0.3
branch: task/TSK-060-time-display-records
depends_on: [TSK-059]
scope: [crates/cli/src/context.rs, crates/cli/src/context/**, crates/cli/src/cli.rs, crates/cli/src/commands/records/output.rs, crates/cli/src/commands/records/output/**, crates/cli/src/commands/records/history.rs, crates/cli/src/commands/records/history/**, crates/cli/src/commands/records/show.rs, crates/cli/src/commands/records/related.rs, crates/cli/src/commands/records/values.rs, crates/cli/src/commands/records/values/**, crates/cli/src/commands/status/**, crates/cli/tests/**, crates/acceptance/tests/** (only assertions on times in text output), wiki/pages/cli/**]
wiki:
  - wiki/pages/cli/find/list.md   # record list rows and time filters
  - wiki/pages/cli/find/history.md   # history lines start with the time of the event
  - wiki/pages/cli/commands.md   # how a global option is added and how binary tests are laid out
  - wiki/pages/testing/acceptance-0-3.md   # fixing time and zone in tests (ITIL_NOW, TZ as a POSIX rule)
  - wiki/pages/cli/find/views.md   # view columns on record list --view
rounds: { review: 2/3, defect: 0/3 }
approved_by: owner (chat, 2026-11-18 — REQ-003 §6 "agree, do it")
---
## Must read
[worker, reviewer]
- wiki/pages/cli/find/status.md   # the closest model: status rows and view columns share one row printer with record list; TSK-058 columns
- wiki/pages/cli/records/typed-times.md   # Context::local_now, ITIL_NOW, TZ and the typed-time reading that must also accept the new form
- wiki/pages/cli/records/README.md   # `record show`: the lines (created, updated, values) to change
- wiki/pages/metamodel/time-input.md   # the kernel side: the zone is given; TSK-059 adds the people's form here or in metamodel/time-display.md (exists after TSK-059)

## Goal
Every time in the text output of `record show`, `record list`, `record history` and `itil status` (view columns
included) prints in the people's form of TSK-059 in the local zone; a global `--utc`, or `ITIL_UTC=1`, prints it
in UTC; and the people's form is accepted wherever a time is typed (REQ-003 §6).

## Acceptance criteria
```gherkin
Scenario: A record for people
  Given CHG-1 with planned_start 2026-11-19T08:00:00Z and the zone Europe/Warsaw
  When `itil record show CHG-1`
  Then planned_start prints "19.11.2026 09:00", and created and updated print in the same form

Scenario: Status columns
  Given a reservation from 2026-11-18T09:15:00Z to 11:15:00Z
  When `itil status` runs in Europe/Warsaw
  Then its row shows "18.11.2026 10:15" and "18.11.2026 12:15"

Scenario: UTC on request
  When the same runs with `--utc`, or with ITIL_UTC=1
  Then the times print as "18.11.2026 09:15 UTC" and "18.11.2026 11:15 UTC"

Scenario: JSON unchanged
  Then every `--json` output gives the stored RFC 3339 values as before

Scenario: Paste back
  When `itil record set CHG-1 --set planned_start="19.11.2026 09:00"`
  Then it is accepted and stored as 2026-11-19T08:00:00Z
```

## Constraints
- Stored values never change form. Only text output and typed input are touched.
- Existing tests that read times from text output may change those assertions only.
- `cli.rs`: only this task's own lines (ADR-012). Tests fix the zone with TZ and the time with ITIL_NOW.

## Out of scope
- Conflict messages and reserve, release, extend output (TSK-061).

## Testing notes
- Binary tests with TZ set to a POSIX rule; one test with `--utc` and one with ITIL_UTC=1.

## Release notes
- Times print as 18.11.2026 14:30 in local time; `--utc` prints UTC.

## Log
- 2026-11-18 Leader: references set by the librarian @ 8faf941. Scope adds records/related.rs (prints shared
  datetime values) and records/values.rs, values/** (typed input, if the paste-back needs a change there).
  cli/find/status.md is near 600 words: a split under wiki/pages/cli/ is in scope.
- 2026-11-18 Leader (from TSK-059): call kernel::write_time(moment, &zone) / write_time_utc(moment); read_time already reads the dotted form. typed-times.md does not list the dotted form yet.
- 2026-11-18 Leader (from TSK-059): wiki/pages/cli/records/typed-times.md does not list the dotted form yet — in scope (wiki/pages/cli/**).
- 2026-11-18 Leader: dispatched to the worker (wave 6), branch from release/0.3 @ 183b7cb.
- 2026-11-18 Leader: worker submission @ 7054316 (on release/0.3 @ f4d35a2): `Context::time_writer()`; a value is
  printed as a time when it parses as one (not by field kind); `--utc`, ITIL_UTC; tests run with TZ=UTC0.
  Wiki lines (worker):
  Wiki: must-read wiki/pages/cli/find/status.md — status rows and view columns share one row printer with record list (`records::record_rows`), so the time writer goes into record_rows and both stay aligned
  Wiki: must-read wiki/pages/cli/records/typed-times.md — `Context::local_now` picks the zone from TZ (a POSIX rule in tests) else /etc/localtime else UTC; the time writer reuses that same zone
  Wiki: must-read wiki/pages/cli/records/README.md — `record show` prints created/updated and `name: value` lines for built-in values then fields; those are the lines changed
  Wiki: must-read wiki/pages/metamodel/time-input.md — the kernel takes the zone as given and reads no zone itself; the CLI passes it to write_time/read_time (form details from metamodel/time-display.md)
  Wiki: also used wiki/pages/metamodel/time-display.md, wiki/pages/cli/commands.md, wiki/pages/cli/find/history.md, wiki/pages/cli/find/views.md, wiki/pages/testing/acceptance-0-3.md
  Wiki: created wiki/pages/cli/records/times-for-people.md
  Wiki: updated wiki/pages/cli/README.md (--utc row), wiki/pages/cli/commands.md (time_writer, TZ=UTC0 in support), wiki/pages/cli/find/history.md, wiki/pages/cli/find/status.md, wiki/pages/cli/records/README.md, wiki/pages/cli/records/typed-times.md (people's form accepted)
- 2026-11-18 Leader: sent to the reviewer (round 1).
- 2026-11-18 Leader: review round 1 — CHANGES REQUESTED: (1, blocking) context.rs 251 lines with no exception.
  Decisions: scope adds context/** to split TimeWriter out; `record show` decides by field kind (a text field holding
  a timestamp prints as text), status columns and history stay value-based (documented); `--utc` in the acceptance
  tests accepted. Merge with release/0.3 @ 0e83112 passes. Sent back (round 2/3). Wiki lines (reviewer):
  Wiki: must-read wiki/pages/cli/find/status.md — status rows and view columns come from `records::record_rows`, shared with `record list`, so I checked that `RecordList` keeps the same layout through `rows_with_cells`.
  Wiki: must-read wiki/pages/cli/records/typed-times.md — `Context::local_now` takes the zone from `TZ`, then /etc/localtime, then UTC. `time_writer` reuses `local_zone()`, so printing and paste-back use the same zone.
  Wiki: must-read wiki/pages/cli/records/README.md — `record show` prints created/updated and then `name: value` lines for built-in values and fields. These are the lines changed in `RecordDetails`.
  Wiki: must-read wiki/pages/metamodel/time-input.md — `read_time` reads `DD.MM.YYYY HH:MM` with an optional `UTC` or offset. That is why the offset printed for the repeated hour reads back exactly (I tried it by hand).
  Wiki: read wiki/pages/development/reviewing.md, wiki/pages/metamodel/time-display.md, wiki/pages/cli/find/views.md, .claude/rules/clean-code.md
  Wiki: also used wiki/pages/cli/find/history.md, wiki/pages/cli/commands.md, wiki/pages/cli/records/times-for-people.md (new)
  Wiki: missing — wiki/pages/development/reviewing.md does not mention that the acceptance harness sets no `TZ`, so text-time assertions there need `--utc` or a zone. Noted in /home/adam/projects/itil-mngr/agents/reviewer/time-display-cli-probes.md
- 2026-11-18 Leader: worker submission round 2 @ 569de91 (on a merge of release/0.3 @ b7f355e): context.rs 153
  lines (clock.rs, time_writer.rs); `record show` by field kind; history quotes a non-time due. Wiki lines (worker):
  Wiki: must-read wiki/pages/cli/find/status.md — status rows and view columns share one row printer with record list; status columns stay value-based through `record_rows`
  Wiki: must-read wiki/pages/cli/records/typed-times.md — the zone comes from TZ, else /etc/localtime, else UTC; that code moved unchanged into `context/clock.rs`, and the page now says so
  Wiki: must-read wiki/pages/cli/records/README.md — `record show` prints built-in values, then fields, one `name: value` line each; the field lines now print by kind
  Wiki: must-read wiki/pages/metamodel/time-input.md — the kernel takes the zone as given; the CLI's `TimeWriter` passes it to write_time
  Wiki: also used wiki/pages/development/reviewing.md (the exception-comment rule in finding 1)
  Wiki: updated wiki/pages/cli/records/times-for-people.md, wiki/pages/cli/find/history.md, wiki/pages/cli/records/typed-times.md
- 2026-11-18 Leader: sent to the reviewer (round 2).
- 2026-11-18 Leader: review round 2 — PASS (merge with release/0.3 @ aa90755 passes all groups). Wiki lines:
  Wiki: must-read wiki/pages/cli/find/status.md — status columns go through `records::record_rows`, which still decides by the value, as the Leader decided.
  Wiki: must-read wiki/pages/cli/records/typed-times.md — the zone comes from `TZ`, then /etc/localtime, then UTC; that code moved unchanged into `context/clock.rs`, and the page now says so.
  Wiki: must-read wiki/pages/cli/records/README.md — `record show` prints built-in values first, then the fields as `name: value` lines; the field lines now print by kind.
  Wiki: must-read wiki/pages/metamodel/time-input.md — the kernel is given the zone; `TimeWriter` passes it to `write_time`, and I confirmed that a printed time reads back.
  Wiki: read wiki/pages/development/reviewing.md, wiki/pages/cli/records/times-for-people.md, wiki/pages/storage/query/view-running.md
  Wiki: also used .claude/rules/clean-code.md (rule 11 and its Exceptions section)
- 2026-11-18 Leader: merged into release/0.3 (eb2f975); `scripts/check.sh` all groups pass.
