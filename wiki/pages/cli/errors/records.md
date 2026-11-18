---
covers: [crates/cli/src/failure.rs, crates/cli/src/failure/conflict.rs, crates/cli/tests/conflicts*.rs, crates/kernel/src/records/error.rs, crates/kernel/src/relations/error.rs]
reviewed: 2026-11-18
---
# Refusals of the record and link commands

Split from `README.md` (every command and the setup commands). Exit code 1, one `error:` line per problem; a taken
window exits with 3 (below).

- `record show|set|move|history`, an unknown record: `there is no record "CON-9"`.
- `record create|set`, an invalid value: one line per problem, for example `vendor_name: is required`;
  in `--json` the heading is `the changes cannot be made` (set) or `the record is invalid` (create).
- `record set`, an unreadable value: `"x" is not written name=value`, `"x" is not a number`.
- `record create|set`, an unreadable time in `--set` or `--due`: `planned_start: cannot read time "soon": give now,
  +2h, …` (`--due: cannot read time …`), naming the input and the forms read (`../records/typed-times.md`).
- Any command reading a typed time, `ITIL_NOW` set to no exact time: `ITIL_NOW "x" is not an exact time such as
  2026-11-18T09:15:00Z`.
- `record create|set`, a built-in value: `scope: cannot be set while the built-in trait scope is off`,
  `assignee: is required` (blank), `"x" is not a known scope`, `"x" is not a known
  user` (enforced); a value given to its option and to `--set` (or `--clear`, set only):
  `assignee: give either its option or --set, not both`.
- `record move`, no such transition: `the workflow does not allow moving from "a" to "b"`.
- `record create|set|move`, an exclusive window taken (`../../storage/persisting/exclusive-windows.md`): **exit
  code 3**, one line per open record in the way, `DB-3 is held by alice from 18.11.2026 10:00 until 18.11.2026
  14:30 (RSV-5)` (the rule's key values, strings unquoted and joined by `, `; ` by <holder>` left out when nobody
  holds it). The times are for people, in the local zone or with `--utc` / `ITIL_UTC` in UTC (`18.11.2026 09:00
  UTC`, `../records/times-for-people.md`, TSK-061): `Context::print_failure` hands its `time_writer()` to
  `Failure::for_people`, the one `Report` of a failure. In `--json`: `"error": "the window overlaps open records
  with the same key"` (storage's heading, which `tests/pack_reservations.rs` relies on), the lines as `problems`
  with the stored times (`2026-11-18T10:00:00Z`, as before), and `conflicts`, one object per record: `key`,
  `holder` (null for none), `start`, `end` (stored), `trait`, `on` (key field → value). Lines and objects are
  built in `src/failure/conflict.rs`; the kernel's own refusals of the same write (an invalid value) come first,
  exit 1.
- `reserve|extend`, a taken window: the same exit code 3 and lines; their other refusals: `../reservations.md`.
- `record list`, an unknown trait: `there is no trait "x"`; `record list`, `view`, `status`: `find/refusals.md`.
- `link add|remove`: `unknown relation kind "k"; the known kinds are ...`, `a record cannot be linked to
  itself`, `the records are already linked that way`, `the records are not linked that way`.
