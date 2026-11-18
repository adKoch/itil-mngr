---
covers: [crates/cli/src/failure.rs, crates/kernel/src/records/error.rs, crates/kernel/src/relations/error.rs]
reviewed: 2026-11-18
---
# Refusals of the record and link commands

Split from `README.md` (every command and the setup commands). Exit code 1, one `error:` line per problem.

- `record show|set|move|history`, an unknown record: `there is no record "CON-9"`.
- `record create|set`, an invalid value: one line per problem, for example `vendor_name: is required`;
  in `--json` the heading is `the changes cannot be made` (set) or `the record is invalid` (create).
- `record set`, an unreadable value: `"x" is not written name=value`, `"x" is not a number`.
- `record create|set`, an unreadable time in `--set` or `--due`: `planned_start: cannot read time "soon": give now,
  +2h, …` (`--due: cannot read time …`), naming the input and the forms read (`../records/typed-times.md`).
- Any command reading a typed time, `ITIL_NOW` set to no exact time: `ITIL_NOW "x" is not an exact time such as
  2026-11-18T09:15:00Z`.
- `record create|set`, a built-in value: `scope: cannot be set while the built-in trait scope is off`,
  `assignee: is required` (blank), `due: expected kind datetime`, `"x" is not a known scope`, `"x" is not a known
  user` (enforced); a value given to its option and to `--set` (or `--clear`, set only):
  `assignee: give either its option or --set, not both`.
- `record move`, no such transition: `the workflow does not allow moving from "a" to "b"`.
- `record list`, an unknown trait: `there is no trait "x"`; `record list`, `view`, `status`: `find/refusals.md`.
- `link add|remove`: `unknown relation kind "k"; the known kinds are ...`, `a record cannot be linked to
  itself`, `the records are already linked that way`, `the records are not linked that way`.
