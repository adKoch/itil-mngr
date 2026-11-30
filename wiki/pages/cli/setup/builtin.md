---
covers: [crates/cli/src/commands/builtin/**, crates/cli/tests/builtin*.rs]
reviewed: 2026-11-30
---
# Built-in trait modes

`itil builtin list | set <trait> <mode>` (`crates/cli/src/commands/builtin/`, TSK-033): the modes of the built-in
traits scope, assignment and due. What a mode allows is the kernel's (`../../metamodel/builtin-traits/README.md`);
storage
keeps it and logs each change (`../../storage/builtin.md`). The values on records are in `../records/README.md`.

- **list** prints one line per trait, `scope       off`, in the order scope, assignment, due. JSON:
  `{"builtin": {"scope": "off", "assignment": "on", "due": "on"}}`.
- **set** prints `assignment is now on`, or `assignment was already on` when nothing changed (no event is logged).
  JSON: `{"builtin", "mode", "changed"}`.
- A trait or mode other than those words is a usage error (exit code 2): clap reads them through
  `BuiltinTrait::named` and `BuiltinMode::named`, so the list `expected one of scope, assignment, due` stays the
  kernel's. A mode the kernel refuses, scope enforced, is exit code 1:
  `error: the built-in trait scope cannot be enforced yet`. `mode_failure` maps `BuiltinModeError` to a `Failure`;
  `pack::create_database` uses it too.

## A database made by 0.1
Its types have the old `assignment` trait. `builtin set assignment on` (or `enforced`) moves each record's
`assignee` and `assignment_group` to its built-in values and removes the trait (`../../storage/builtin.md`).
`record history` shows `assignee: (none) -> "adam"`, then `assignee: "adam" -> (none), the trait assignment was
removed`. A refused move is exit code 1 and changes nothing: `error: the values of the old assignment trait cannot
move to the built-in values: CHG-1 assignee: "bob" is not a known user`. Test: `crates/cli/tests/builtin_upgrade.rs`
(the 0.1 database is written through `storage`).

## What a new database has
- With the pack (`db init`, or a first command on a missing file): assignment and due on, scope off (Leader,
  2026-10-13). `pack.rs` lists them (`BUILTINS_ON`) and `create_database` sets them after loading the pack, in the
  draft file, so the file appears with its modes or not at all (`../packs/new-file.md`).
- `db init --empty`: all three off, like a database made by 0.1.

Tests: `crates/cli/tests/builtin.rs` (modes), `builtin_values.rs` and `builtin_refusals.rs` (values on records,
with scopes and users from `itil scope add` and `itil user add`); `builtin_support.rs` makes the database with
`db init`.
