---
id: TSK-052
title: "CLI: relative times wherever a time is typed"
status: completed
requirement: REQ-003
release: 0.3
branch: task/TSK-052-time-input-cli
depends_on: [TSK-051]
scope: [crates/cli/src/commands/records/values.rs, crates/cli/src/commands/records/values/**, crates/cli/src/commands/records/builtin_options.rs, crates/cli/src/commands/records/create.rs, crates/cli/src/commands/records/change.rs, crates/cli/src/commands/records/change/input.rs, crates/cli/src/commands/records/list.rs, crates/cli/src/commands/records/list/**, crates/cli/src/context.rs, crates/cli/tests/records_times*.rs, crates/cli/tests/records_filters_refusals.rs (one assertion), crates/cli/tests/support/**, wiki/pages/cli/**]
wiki:
  - wiki/pages/cli/records/set.md   # `record set` reads the same values; its refusal headings
  - wiki/pages/cli/find/view-files.md   # relative times in view files, already in 0.2
  - wiki/pages/storage/query/view-running.md   # the kernel's relative offsets the new forms must agree with
  - wiki/pages/cli/errors/records.md   # the messages of an unreadable value
  - wiki/pages/development/reviewing-probes.md   # the binary has no clock override; tests write times relative to now
rounds: { review: 2/3, defect: 0/3 }
approved_by: owner (chat, 2026-11-18 — REQ-003 "Approved")
---
## Must read
[worker, reviewer]
- wiki/pages/cli/records/README.md   # closest model: how `--set` reads a value by its field's kind, and `--due`
- wiki/pages/cli/find/list.md   # `--where` comparisons on datetimes and their refusals
- wiki/pages/cli/commands.md   # `Context::now()`, `Failure::rejected` and usage errors (exit code 2)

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

Scenario: Unreadable times are refused
  When `--set planned_start=soon`
  Then exit code 1, naming the field, the input and the forms that are read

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
- 2026-11-18 Leader: references set by the librarian @ 555ca9e.
- 2026-11-18 Leader: dispatched to the worker (wave 2), branch from release/0.3 @ cba34aa.
- 2026-11-18 Leader: worker Exception (no code written): the readers of `--set`/`--due` for record create and set
  are called from create.rs, change.rs and change/input.rs (outside scope), which pass no Context. Decision: option
  A, the recommended one: scope adds those three files, only to pass the reading time. Accepted within the task:
  the local zone comes from TZ, then /etc/localtime, then UTC (jiff's existing `std` feature, no new dependency);
  `ITIL_NOW` (exact RFC 3339) fixes the time typed times are read against, for tests — on the RC trade-offs.
- 2026-11-18 Leader: worker Exception @ d1f5d13 (WIP): exit code 2 for an unreadable time needs a new Failure case
  in failure.rs (outside scope, and TSK-053's). Decision: option C — the AC's "exit code 2" was the Leader's
  wording, not REQ-003's; an unreadable time is a refusal with exit 1, like unreadable numbers in 0.2. AC 3 amended.
- 2026-11-18 Leader: worker Exception @ 8312259: records_filters_refusals.rs expects `--due-before tomorrow` to be
  refused, which this task makes valid. Decision: option A — scope adds that file, one assertion, now with "soon".
- 2026-11-18 Leader: worker submission @ 957ca66 (rebased on release/0.3 @ 3a59330), all groups pass. Wiki lines:
  Wiki: must-read wiki/pages/cli/records/README.md — `--set` reads a value by its field's kind in `values.rs`, and an unreadable value is `Failure::rejected` listing every one; typed times use the same path
  Wiki: must-read wiki/pages/cli/find/list.md — `--where` values are read like `--set` and `--due-before` is `due < TIME`; both now read typed times, and the refusals stay exit code 1
  Wiki: must-read wiki/pages/cli/commands.md — `context.now()` is what goes to storage; `context.local_now()` was added next to it for typed times
  Wiki: also used wiki/pages/metamodel/time-input.md — `read_time` forms; kernel tests build Warsaw from a POSIX rule (the CLI unit and binary tests do the same)
  Wiki: also used wiki/pages/architecture/README.md — jiff is built without its system zone features, so the CLI reads the TZif file itself
  Wiki: also used wiki/pages/development/reviewing-probes.md — the binary had no clock override
  Wiki: created wiki/pages/cli/records/typed-times.md
  Wiki: updated wiki/pages/cli/records/README.md, wiki/pages/cli/find/list.md, wiki/pages/cli/commands.md, wiki/pages/cli/errors/records.md
  Wiki: updated (ADR-012, outside scope) wiki/pages/development/reviewing-probes.md (the "no clock override" line), wiki/pages/metamodel/time-input.md (the "Where the CLI accepts them is TSK-052" pointer)
- 2026-11-18 Leader: sent to the reviewer (round 1).
- 2026-11-18 Leader: review round 1 — CHANGES REQUESTED: (1, blocking) `record set --due soon` is refused alone,
  before other problems are listed (set.md says all are listed); (2, blocking) errors/records.md still lists an
  unreachable `due: expected kind datetime`. Non-blocking: (3) TZ file read without a size cap; (4) unknown TZ name
  falls back to /etc/localtime. All ACs otherwise met; merge with release/0.3 @ b363c8c passes. Sent back (round 2/3).
  Wiki lines (reviewer):
  Wiki: must-read wiki/pages/cli/records/README.md — `--set` reads a value by its field's kind in `values.rs`, and an unreadable value is `Failure::rejected` listing every one; I checked that the datetime branch follows this, and it does except for `--due` on set (item 1)
  Wiki: must-read wiki/pages/cli/find/list.md — `--due-before` is `due < TIME` and its refusals listed the kernel's `due: expected a value of kind datetime`; I used it to look for the same now-unreachable message elsewhere (item 2)
  Wiki: must-read wiki/pages/cli/commands.md — `context.now()` is the time passed to storage and the kernel reads no clock; I checked that `local_now()` changes only how typed times are read and that created/updated still come from `now()` (probe: `created` was the wall clock while ITIL_NOW was set)
  Wiki: also used wiki/pages/cli/records/set.md (item 1), wiki/pages/cli/errors/records.md (item 2), wiki/pages/architecture/README.md (jiff's system-zone features stay off), wiki/pages/storage/query/sql.md (datetimes compare as instants), wiki/pages/development/reviewing.md (merge-result check)
  Wiki: read wiki/pages/metamodel/time-input.md via crates/kernel/src/time_input.rs
- 2026-11-18 Leader: worker submission round 2 @ 17623c7 (feat rebased as 14ecac1 on release/0.3 @ 77007b0):
  record set lists an unreadable --due with the other problems; zone file read capped at 64 KiB. Trade-off:
  `Command::Record` is at clippy's large_enum_variant limit (boxing it is in cli.rs, TSK-055's scope). Wiki lines:
  Wiki: must-read wiki/pages/cli/records/README.md — `--set` reads values by kind and an unreadable value is `Failure::rejected`, listing every one; `--due` on set now follows the same "list every problem" pattern
  Wiki: must-read wiki/pages/cli/find/list.md — `--where` and `--due-before` refusals are exit code 1; unchanged in this round
  Wiki: must-read wiki/pages/cli/commands.md — `Failure::rejected` with one `error:` line per problem; used for the merged set refusal
  Wiki: also used wiki/pages/cli/records/set.md — "the refusal lists both kinds of problem" (review finding 1)
  Wiki: updated wiki/pages/cli/records/set.md, wiki/pages/cli/records/typed-times.md, wiki/pages/cli/errors/records.md
- 2026-11-18 Leader: sent to the reviewer (round 2).
- 2026-11-18 Leader: review round 2 — PASS (merge with release/0.3 @ 9b52480 passes all groups). Note:
  `Command::Record` at clippy's large_enum_variant limit → TSK-055 (cli.rs in its scope). Wiki lines (reviewer):
  Wiki: must-read wiki/pages/cli/records/README.md — an unreadable value is `Failure::rejected`, listing every one; I checked that an unreadable `--due` on set now joins that list
  Wiki: must-read wiki/pages/cli/find/list.md — `--due-before` is `due < TIME` with exit-code-1 refusals; this round leaves it unchanged
  Wiki: must-read wiki/pages/cli/commands.md — `Failure::rejected` prints one `error:` line per problem and in JSON the heading plus the list; I checked this on the merged set refusal (human and `--json`)
  Wiki: also used wiki/pages/cli/records/set.md (the refusal lists both kinds of problem; now true for `--due`), wiki/pages/cli/errors/records.md, wiki/pages/cli/records/typed-times.md, wiki/pages/development/reviewing.md (merge-result check)
- 2026-11-18 Leader: merged into release/0.3 (167badd); `scripts/check.sh` all groups pass.
