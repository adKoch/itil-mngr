---
covers: [crates/kernel/src/time_input.rs, crates/kernel/src/time_input/**]
reviewed: 2026-11-18
---
# Times and lengths people type

Built in TSK-051 (REQ-003 §2.2). `read_time(input, &LocalNow { now, zone })` turns what a person types for a time
into a UTC `jiff::Timestamp`; `read_duration(input)` turns a length into a `jiff::SignedDuration`. Where the CLI
reads them (TSK-052): `../cli/records/typed-times.md`.

## What is read
- `now`: the given `now`.
- An offset from now: a jiff span, friendly (`+2h`, `-30m`, `+1d`, `2h`; jiff also reads `1d2h`, `1.5h`, `2 hours`,
  `1 day ago`) or ISO 8601 (`-P1D`), in weeks, days, hours, minutes and seconds, a day counted as 24 hours. This is
  the same reading as a view's `{"now": "-24h"}` (`../storage/query/view-running.md`), so `+1d` across a
  daylight-saving change is 24 hours, not the same clock time.
- `today` or `tomorrow`: the start of that local day; followed by `HH:MM` (or `HH:MM:SS`, or a bare hour: `today 14`),
  that local time.
- ISO 8601 with an offset (`2026-11-20T08:00Z`, `2026-11-20T09:00+01:00`) is that instant; without one
  (`2026-11-20T09:00`) it is local time, and a date alone (`2026-11-20`) is the start of that local day.
- The form times are written in for people (TSK-059, `time-display.md`): `DD.MM.YYYY` alone (the start of that local
  day), or with `HH:MM` or `HH:MM:SS` (local time), each optionally followed by `UTC` or an offset (`+01:00`), which
  makes it that instant: `18.11.2026 14:30`, `18.11.2026 14:30:15 UTC`, `25.10.2026 02:30 +01:00`. A day or clock
  that does not exist (`31.02.2026`, `18.11.2026 25:00`) is refused. The year is exactly four digits: `01.12.26`,
  `01.12.026` and `18.11.-0001` are refused, no century is guessed (jiff's `%Y` alone would read `26` as the year
  26; TSK-059 review, Leader 2026-11-18); `18.11.0099` is the year 99. The clock is jiff's `Time`, as after
  `today`, so it also takes a bare hour (`18.11.2026 14`), `1430` and fractions (`14:30:15.5`). The reading is in
  `time_input/dotted.rs`.
- Keywords and `UTC` are read in any case; spaces around the input are ignored.
- A length is a span as above that is not negative (`2h`, `90m`, `1d`, `PT2H`).

Anything else is refused: `TimeInputError::UnreadableTime` / `UnreadableDuration`, whose message names the input
and lists the forms read. Months, years, weekday names and a bare `14:00` are not read; neither is an offset that
leaves jiff's range (up to year 9999). A time naming a zone (`2026-11-20T09:00[America/New_York]`, RFC 9557) is
refused, with or without an offset: jiff's parsers drop the annotation and the kernel has no zone database to honour
it, so it would otherwise be read in another zone than the one named (TSK-051 review).

## The time zone is given
The kernel reads no clock and no time zone (ADR-008); the workspace builds `jiff` without its zone database features
(`../architecture/README.md`). So the caller gives the `TimeZone`. Kernel tests build Europe/Warsaw from its POSIX
rule (`TimeZone::posix("CET-1CEST,M3.5.0,M10.5.0/3")`), which needs no zoneinfo files.

A local time skipped by a daylight-saving change (`today 02:30` on the last Sunday of March in Warsaw) is read as the
time after the gap (03:30 CEST), jiff's "compatible" choice; a time that happens twice is read as the first one.

## Tests
`crates/kernel/src/time_input/tests.rs`: the REQ-003 examples at 2026-11-18 10:15 Warsaw, both daylight-saving
change days, the refusals, and the dotted form; the round trip with the written form is in
`time_display/tests.rs`.
