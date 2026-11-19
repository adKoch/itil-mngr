---
covers: [crates/cli/src/context.rs, crates/cli/src/context/time_writer.rs, crates/cli/src/commands/records/show.rs, crates/cli/src/commands/records/output.rs, crates/cli/src/commands/records/output/**, crates/cli/src/commands/records/history/**, crates/cli/src/commands/status/report.rs, crates/cli/tests/records_times_display.rs]
reviewed: 2026-11-18
---
# Times printed for people

Built in TSK-060 (REQ-003 §6). The text output of `record show`, `record history`, `itil status` (view columns
included), a conflict and the lines of `reserve`, `release` and `extend` writes every time in the kernel's people's form
(`../../metamodel/time-display.md`): `19.11.2026 09:00` in the local zone.
`record list` prints no time (`key  state  title`).
JSON is untouched: the stored RFC 3339 values.

## The zone: `--utc` and `ITIL_UTC`
- The local zone is the one typed times are read in (`TZ`, else `/etc/localtime`, else UTC; `typed-times.md`).
- The global `--utc`, or `ITIL_UTC` set to anything but empty or `0`, writes UTC instead: `18.11.2026 09:15 UTC`.
- What is printed reads back: `--set planned_start="19.11.2026 09:00"` and `"19.11.2026 09:00 UTC"` are typed times
  (`typed-times.md`), so a time can be copied from the output into a command.

## Printing a time: `Context::time_writer()`
The one entry point (TSK-061: conflicts, release, extend): `context.time_writer()` gives a `TimeWriter`
(`context/time_writer.rs`), local or UTC as above. `write(moment)` writes a `jiff::Timestamp`;
`write_stored(text)` writes a stored time and gives back as it is a text that is no exact time. A `Report` takes
the writer as a field, so `human()` uses it and `json()` ignores it (`RecordDetails`, `History`, status's
`Dashboard`); `record_rows(records, columns, &times)` writes the times of view columns.

## Conflicts and reservation lines (TSK-061)
A conflict (exit 3, stderr) is written by `Failure::for_people(&TimeWriter)` (`failure/conflict.rs`), which
`Context::print_failure` calls; `Failure` is no `Report`. `release` and `extend` write their end the same way
(`cli/reservations.md`). JSON (`problems`, `conflicts`, the saved record) keeps the stored values.

## What counts as a time
- `created`, `updated`, the event time of a history line, the built-in `due`.
- `record show`: a field by its kind, datetime or list of datetimes (`shown_field`, `output/people.rs`); `show.rs`
  reads the type's fields. A text field holding an exact time stays quoted text (TSK-060 review).
- History and status columns: a field value that is an exact time (it parses as a `jiff::Timestamp`), also as a
  list item. The value decides, not the kind, so a field of a removed trait in history and a column over several
  types need no types read; a text field holding an exact time prints for people there, its stored value and JSON
  as stored (Leader, 2026-11-18).
- Other built-in values (assignee, group, scope) are names and print as stored.

## The forms
- `record show`: `created: 18.11.2026 10:15:07`; a field `planned_start: 19.11.2026 09:00`, without quotes; a list
  of times `[19.11.2026 09:00,19.11.2026 10:30]`; other values as JSON, as before.
- `record history`: `18.11.2026 10:15:07  planned_end: 02.11.2026 09:00 -> 03.11.2026 09:00`; the due as
  `due: (none) -> 19.11.2026`; a due that is no exact time stays quoted (`history/lines.rs`).
- Status columns: `18.11.2026 10:15  18.11.2026 12:15`, padded like every column (`../find/status.md`).

## Tests
`crates/cli/tests/records_times_display.rs` (Warsaw as a POSIX `TZ`, `ITIL_NOW`; a view of every reservation's
window, so the rows do not depend on the clock); unit tests in `output/people/tests.rs` and
`history/lines/tests.rs`. `tests/support/mod.rs` sets `TZ=UTC0` and removes `ITIL_UTC` for every binary test,
so a test that reads a time from text output gets the same text on every machine; a test needing another zone
sets `TZ` itself.
