---
covers: [crates/kernel/src/time_display.rs, crates/kernel/src/time_display/**]
reviewed: 2026-11-18
---
# Times written for people

Built in TSK-059 (REQ-003 §6.1, §6.3). The kernel writes a stored time (a UTC `jiff::Timestamp`) the way people
read it; `read_time` reads every form written here back (`time-input.md`; ADR-011 rule 3, `development.md`).

## Calling it
- `write_time(moment, &zone) -> String`: in the given `TimeZone` (the caller's local zone; the kernel reads none,
  ADR-008).
- `write_time_utc(moment) -> String`: in UTC, marked ` UTC`.
Both are exported from the kernel root. Neither fails: every `Timestamp` has a local time in every zone.

## The form
`DD.MM.YYYY HH:MM:SS`, shortened without losing a whole second:

| Instant | Europe/Warsaw | UTC |
|---|---|---|
| 2026-11-18T13:30:15Z | `18.11.2026 14:30:15` | `18.11.2026 13:30:15 UTC` |
| 2026-11-18T13:30:00Z | `18.11.2026 14:30` | `18.11.2026 13:30 UTC` |
| 2026-11-17T23:00:00Z | `18.11.2026` (midnight) | `17.11.2026 23:00 UTC` |

- Fractions of a second are dropped, not rounded (`…13:30:15.32Z` is `14:30:15`); so a time in the first second
  after midnight is written as the day alone.
- A local time that happens twice, in the hour repeated when the clocks go back, is followed by its offset:
  `25.10.2026 02:30 +02:00` (summer time) and `25.10.2026 02:30 +01:00` (winter time). Without it the second one
  would read back as the first (`time-input.md`, "compatible"), breaking the round trip. Every other local time is
  written without an offset. A time skipped when the clocks go forward is never written: no instant has it.

## Tests
`crates/kernel/src/time_display/tests.rs`: the REQ-003 examples, both Warsaw daylight-saving change days, and a
round trip of a time every 61 seconds over those two days, written in Warsaw and in UTC and read back in Warsaw.
