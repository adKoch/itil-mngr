---
covers: [crates/cli/src/commands/reservations/**, crates/cli/tests/reservations*.rs]
reviewed: 2026-11-18
---
# Reserve, release and extend

Built in TSK-055 (REQ-003 §2.4, §2.5). `itil reserve <record> [--from TIME] (--for DURATION | --until TIME)
[--holder USER] [--purpose TEXT]`, `itil release <reservation>`, `itil extend <reservation> (--for DURATION |
--until TIME)`; the module is `crates/cli/src/commands/reservations/`. The type, trait and states they use:
`../metamodel/itil-pack/reservations.md`.

## Shortcuts over the record commands
Each is the storage call `record create`, `set` or `move` makes, so the records, events, history and the
exclusive-window check are the same. A taken window exits with 3 and names the holder, the window and the
reservation (`errors/records.md`); expiry needs no daemon, as a window that ended no longer overlaps one starting now.
- **reserve** creates a record of the pack type `reservation` (fixed: the command reserves through the pack's
  type), titled `RES-1 for adam`, with `resource`, `holder`, `start`, `end` and, when given, `purpose`. It prints
  only the new key (`RSV-3`), so a script can take it as `record create`'s.
- **release** moves the end to now while the window runs (a `set` of `end`), then moves the record to the first
  state of category done its workflow allows (`done`): two events in two writes, like `record set` then `record
  move`. A window not yet started, or already over, keeps its end (an end before the start is refused; an end
  moved to now would lengthen a past window). Prints `RSV-3 released; it ends at <end>`.
- **extend** sets `end`: `--for` adds the length to the current end, `--until` gives the new end (it may be
  earlier). Prints `RSV-3 ends at <end>`.
- JSON of all three: `{id, key, record}`, the object of `record create` (`output.rs` keeps its own copy, as the
  records module's is private to it).
- `release` and `extend` take any record whose type has the `reservation` trait, in an open state (category new or
  active); anyone may change any reservation (REQ-003 §4).

## Times and holder
- `--from` (default `now`) and `--until` are typed times read at `Context::local_now()` (`records/typed-times.md`),
  `--for` a length (`kernel::read_duration`). `--from` and `--until` take a leading `-` (`--from -30m`,
  clap `allow_hyphen_values`); `--for` does not, so `--for -1h` is a usage error.
  The stored times are UTC as jiff prints them (`2026-11-18T09:15:00Z`); `ITIL_NOW` fixes now in tests.
- Printed lines and conflicts give times for people (TSK-061, `records/times-for-people.md`): `RSV-3 ends at
  18.11.2026 15:30`, `… 14:30 UTC` with `--utc`; JSON keeps the stored values.
- Exactly one of `--for` and `--until` (a clap group, `window.rs`): neither, or both, is a usage error, exit 2.
- The holder is `--holder`, else me (`setup/me.md`); with neither, the command is refused (exit 1) with
  `HOW_TO_SET_ME`.
- The resource must be a record that exists (Leader's note, 2026-11-18: `reserve` decides): it is looked up by key
  or id and stored by key, so a typo is refused (`there is no record "RES-9"`) instead of reserving nothing. Any
  record can be the resource, not only `RES` ones. `record create reservation` does not check this.

## Refusals (exit code 1)
- `the time cannot be read`: `--from: cannot read time "x": …`, `--until: …`, `--for: cannot read duration "x": …`.
- ``a reservation needs a holder: pass --holder, or set ITIL_USER or run `itil db set me <user>` ``.
- `RES-1 is not a reservation`; `RSV-3 is done; only an open reservation can be released` (or `extended`).
- `end: must be after start` (the kernel), for example `--until` before `--from`.

## Tests
`crates/cli/tests/reservations.rs` (reserve), `reservations_release.rs` (release, extend), `reservations_times.rs`
(times printed; `TZ` Warsaw) run the binary on a pack database with RES-1 at `ITIL_NOW` 2026-11-18T09:15:00Z,
`TZ=UTC` (`reservations_support.rs`), `ITIL_USER` per command.
