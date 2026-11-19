---
covers: [crates/cli/src/failure.rs, crates/cli/src/failure/**, crates/storage/src/error.rs, crates/kernel/src/traits/error.rs, crates/kernel/src/types/error.rs, crates/kernel/src/relations/error.rs, crates/kernel/src/records/error.rs]
reviewed: 2026-11-18
---
# Errors and exit codes by command

The one home of the refusals of every command group (the messages were read from the code and tried with the built
binary). Here: how errors are shown, the refusals of every command and of the setup commands; records and links in
`records.md`, finding in `find.md`.

## How errors are shown
- Exit code 0 on success, 1 when the kernel or storage refuses, a command rejects its input or the output cannot be
  written, 2 for a usage error (unknown command or option, clap shows the usage), 3 for an exclusive-window
  conflict: the input is right but the window is taken (`records.md`, REQ-003 §2.1, TSK-053).
- A refusal writes `error: <problem>` to stderr, one line per problem (a record with several failed checks lists
  each). With `--json` stderr holds `{"error": <summary>, "problems": [<line>, ...]}`.
- `Failure` (`src/failure.rs`) holds the cases; a command returns `Result<(), Failure>` and `main` prints and exits.
- A file that is not valid TOML is one `error:` line naming the file, the parser's message and its line number:
  `src/toml_problem.rs` joins the message's lines (the parser may write two) and drops its source excerpt. Every
  command that reads a TOML file uses it (`trait add|edit`, `type add`, `pack import`).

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
- `builtin set`: `the built-in trait scope cannot be enforced yet`; another trait or mode word is a usage error.
- `pack import`, any conflict: `the import is refused; nothing changed`, then one line per item, for example
  `trait "k": the key is in use with a different content`.
- `scope add`: `scope "x" already exists`, `scope key "x y" cannot hold spaces`, `a scope key cannot be blank`,
  `scope "x" needs a name`.
- `record` and `link`: `records.md`; `record list`, `view`, `status`: `find.md`.

Kernel and storage refusals that are not a list of problems carry a heading, for example
`the kernel refused the record change: ...`.
