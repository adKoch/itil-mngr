---
covers: [crates/cli/src/failure.rs, crates/storage/src/error.rs, crates/kernel/src/traits/error.rs, crates/kernel/src/types/error.rs, crates/kernel/src/relations/error.rs, crates/kernel/src/records/error.rs]
reviewed: 2026-10-13
---
# Errors and exit codes by command

How errors are shown is in `README.md`: exit code 0 on success, 1 for a refusal, 2 for a usage error. Each refusal is
`error: <problem>`; with `--json`, `{"error", "problems"}` on stderr. The messages below were read from the code and
tried with the built binary.

## Every command
- `cannot tell where the database is: set HOME, XDG_DATA_HOME or ITIL_DB, or pass a path`.
- `the database is at schema version N, newer than this tool knows (M)`: use a newer `itil`.
- `database error: ...` (SQLite) and `the database holds JSON that cannot be read: ...` (a stored value the kernel
  refuses).

## By command
- `db init`, the file exists: `<path> already exists; nothing changed`.
- `db set me`, a blank value: `me cannot be blank`; another setting name is a usage error (`expected one of me`).
- `trait add|edit`, `type add`, `pack import`, a file that cannot be read or parsed: `cannot read <file>: ...`, or
  `<file> is not a valid ... file: ... (line N)`.
- `trait show`, unknown key: `there is no trait "x"`.
- `trait add`, a key or field name in use: `trait "x" already exists`,
  `field "f" already exists in trait "t"`.
- `trait edit`, a base trait or an unsafe edit: `"x" is a base trait; base traits are fixed`,
  `field "f" cannot be renamed or removed`.
- `trait restore`, nothing to undo: `trait "x" has no removal to undo`.
- `type add`, a wrong key, prefix, trait or workflow: `type "x" already exists`,
  `prefix "x1" must be capital letters A-Z`, `no trait "t" in the library`, `the workflow has no states`.
- `type show|describe`, `record create`, an unknown type: `no type "x"` or `there is no type "x"`.
- `record show|set|move|history`, an unknown record: `there is no record "CON-9"`.
- `record create|set`, an invalid value: one line per problem, for example `vendor_name: is required`;
  in `--json` the heading is `the changes cannot be made` (set) or `the record is invalid` (create).
- `record set`, an unreadable value: `"x" is not written name=value`, `"x" is not a number`.
- `record create|set`, a built-in value: `scope: cannot be set while the built-in trait scope is off`,
  `assignee: is required` (blank), `due: expected kind datetime`, `"x" is not a known scope`, `"x" is not a known
  user` (enforced); a value given to its option and to `--set` (or `--clear`, set only):
  `assignee: give either its option or --set, not both`.
- `builtin set`: `the built-in trait scope cannot be enforced yet`; another trait or mode word is a usage error.
- `record move`, no such transition: `the workflow does not allow moving from "a" to "b"`.
- `record list`, an unknown trait: `there is no trait "x"`; a filter (`find/list.md`): `no type queried has a
  field "x"`, `there is no category "x"; the categories are ...`, `priority: "x" is not a number`,
  `--tag can be given at most 50 times`.
- `link add|remove`: `unknown relation kind "k"; the known kinds are ...`, `a record cannot be linked to
  itself`, `the records are already linked that way`, `the records are not linked that way`.
- `pack import`, any conflict: `the import is refused; nothing changed`, then one line per item, for example
  `trait "k": the key is in use with a different content`.
- `scope add`: `scope "x" already exists`, `scope key "x y" cannot hold spaces`, `a scope key cannot be blank`,
  `scope "x" needs a name`.

Kernel and storage refusals that are not a list of problems carry a heading, for example
`the kernel refused the record change: ...`.
