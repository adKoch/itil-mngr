---
covers: [crates/cli/src/context.rs, crates/cli/src/context/clock.rs, crates/cli/src/commands/records/values.rs, crates/cli/src/commands/records/builtin_options.rs, crates/cli/src/commands/records/list/**, crates/cli/tests/records_times*.rs]
reviewed: 2026-11-18
---
# Typed times in record commands

Built in TSK-052 (REQ-003 §2.2). Where a record command takes a time, it reads the forms of the kernel's
`read_time` (`../../metamodel/time-input.md`): `now`, `+2h`, `-30m`, `+1d`, `today 14:00`, `tomorrow`, ISO 8601,
and the people's form the text output prints (`19.11.2026 09:00`, `… UTC`; `times-for-people.md`).

## Where
- `--set name=value` on a datetime field, and on each item of a list of datetimes (`values.rs`, `read_value`).
- `--due` on `record create` and `record set`, and `--set due=…` (`builtin_options.rs`, `read_times`; `values.rs`).
- `record list`: `--due-before`, and `--where` on a datetime field or on `due`, `created`, `updated`
  (`list/filters.rs`, `list/reading.rs`, `value_kind`).
Text fields and the other built-in values are not touched: `--set summary=+2h` stays `+2h`.

## What is stored
- An exact time that 0.2 already took (it parses as a `jiff::Timestamp`: RFC 3339 with an offset) is kept as
  typed, so 0.2 scripts store the same text (`read_typed_time`).
- Every other form becomes the UTC time it names, as jiff prints it: `tomorrow 09:00` in Warsaw on 2026-11-18 is
  `2026-11-19T08:00:00Z`. A stored value is never relative.
- A filter compares with that UTC time; datetimes compare as instants (`../../storage/query/sql.md`).

## The time and zone: `Context::local_now()`
- Now is the clock, or `ITIL_NOW` when it is set: an exact time (`2026-11-18T09:15:00Z`), so tests fix the time.
  An `ITIL_NOW` that is no exact time is refused (exit code 1). It moves only the reading of typed times; created
  and updated stay `Context::now()`, the clock (Leader, 2026-11-18).
- The local zone: `TZ` (a leading `:` dropped; empty is UTC; a zone name read from `TZDIR` or
  `/usr/share/zoneinfo`, else a POSIX rule such as `CET-1CEST,M3.5.0,M10.5.0/3`), else `/etc/localtime`, else UTC.
  A zone that cannot be read is passed over, so no command fails for want of a zone; a `TZ` naming a zone not
  found falls to `/etc/localtime`, not to UTC as in the C library (TSK-052 review). jiff's own system-zone
  features stay off (`../../architecture/README.md`); the CLI (`context/clock.rs`) reads the TZif file, only a
  regular file and at most 64 KiB (`MAX_ZONE_FILE`, so `TZ=/dev/stdin` cannot block), and hands it to
  `TimeZone::tzif`.
- `create` reads `--due` before the database is opened and refuses an unreadable one alone. `set` leaves an
  unreadable `--due` out (`BuiltinOptions::unreadable_due`) and lists it first among the problems of the other
  edits (`set.md`). `--set` values are read once the field kinds are known; `set` keeps its saving time and its
  reading time together (`change.rs`, `SetTime`).

## Refusals
An unreadable time is refused like an unreadable number, exit code 1 (Leader, 2026-11-18), naming the field or
option, the input and the forms: `planned_start: cannot read time "soon": give now, +2h, …`,
`--due: cannot read time …`, `--due-before: cannot read time …` (`../errors/records.md`).

## Tests
Unit tests read at Wednesday 2026-11-18 10:15 Warsaw (`values/test_clock.rs`, a POSIX zone, no zoneinfo files):
`values/time_tests.rs`, `list/reading/tests.rs`, `list/filters/tests.rs`. Binary tests,
`crates/cli/tests/records_times.rs`, run the binary with `ITIL_NOW` and a POSIX `TZ`
(`records_times_support.rs`); one runs without `ITIL_NOW` and allows the due between the clock before and after
the command. `support/mod.rs` removes `ITIL_NOW`, so no other test sees one from the shell.
