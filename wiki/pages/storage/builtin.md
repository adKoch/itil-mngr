---
covers: [crates/storage/src/builtin.rs, crates/storage/src/builtin/**, crates/storage/src/migrations/0005_builtin_traits.sql, crates/storage/src/record_table.rs]
reviewed: 2026-10-13
---
# Built-in traits and the 0.2 schema

How storage keeps the built-in traits (`../metamodel/builtin-traits/README.md`, REQ-002 §2.1) and what migration `0005`
adds. It is the one migration of 0.2: later 0.2 tasks fill its tables and add none (Leader, 2026-10-13).

## Schema version 5
- `records` gets the columns `scope`, `assignee`, `assignment_group` and `due` (text, NULL = no value), each with
  its own index `records_by_<column>`. A record of 0.1 holds NULL in all four and reads as holding none.
- `builtin_modes`: one row per built-in trait (`scope`, `assignment`, `due`) with its `mode` (`off`, `on`,
  `enforced`), both kept to those words by a `CHECK`. The migration inserts the three rows, all `off`.
- `scopes`, `users`, `groups` and `views` hold managed data like `traits` and `types`: the key in `name` (primary
  key), the rest as JSON in `definition`, in the order added (`rowid`). They start empty; TSK-034, TSK-043 and
  TSK-038 fill them and decide the JSON. `scopes` holds the kernel's `Scope` (`../cli/setup/directory.md`).
- `settings`: one text `value` per `name`, for local settings such as who "me" is (TSK-044).

## Modes
`Database::builtin_modes()` reads the rows through the kernel's `BuiltinModes`, so a row it does not know is refused
(a `StorageError::Json`). `set_builtin_mode(trait, mode, at)` asks the kernel for the change (`change_of`), writes
the row and logs a `builtin_mode_changed` schema event (no record id), in one immediate transaction; the same mode
again returns `None` and logs nothing. A mode the kernel refuses (scope enforced) is a
`BuiltinModeError::Refused`; like `PackError`, the error is its own type because `Database::write` bodies fail only
with a `StorageError`.

## Moving the old assignment trait of 0.1
When `set_builtin_mode` turns assignment on or enforced and the database still has 0.1's `assignment` trait, the
same transaction, after the mode event, moves its values (`builtin/assignment_move.rs`, TSK-035): one
`builtin_changed` event per moved value, then the trait leaves its types and the library like `remove_trait`
(`persisting/removal.md`): `field_cleared` per old value, then `trait_removed`. The cleared run stays right before
`trait_removed`, so `itil trait restore assignment` still gives the old fields their values back (the built-in
values stay too); the restored trait is custom and later mode changes leave it alone. A value the kernel refuses
(assignment enforced, an unknown user) is a `BuiltinModeError::MoveRefused` naming every record and value, and
nothing is kept, not even the mode. `clear_then_log_removal` there copies the order `removal.rs` keeps.
Tests: `tests/builtin_upgrade.rs` (the move) and `builtin_upgrade_left_alone.rs` (no old trait, a custom one, a
restored one); `builtin_upgrade_support.rs` makes the 0.1-shaped database (the trait loaded as base by `load_pack`).

## Values and checks
`record_table` writes the four values on insert and on every update, so `RecordEdit::Builtin` edits are saved like
fields, each with its `builtin_changed` event in the record's history (`persisting/records.md`). Every record
change (`create_record`, `change_record` and the calls built on it, `move_record`) gets a `Schema` with
`with_builtin_rules`: the stored modes and the names in `scopes`, `users` and `groups` (`builtin::rules`). The kernel
then refuses a value its trait does not allow or a name not among them; storage itself never checks a value.
Leader decision (TSK-040, not an owner rule): a stored built-in value counts in every search whatever the trait's
mode: queries, filters, views and `record related` read the columns. Turning a trait off stops setting and checking
the value, not reading it; the value stays on the record.

Tests in `crates/storage/tests/`: `builtin_modes.rs`, `builtin.rs` (values, known names, indexes, tables) and
`builtin_migration.rs` (a file at schema 4, written with the shipped migrations 1 to 4, is opened).
