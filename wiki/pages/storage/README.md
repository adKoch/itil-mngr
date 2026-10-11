---
covers: [crates/storage/**]
reviewed: 2026-10-11
---
# Storage

The SQLite adapter (`crates/storage`, ADR-009). So far: finding the file, migrating it, numbering per type.

## Finding the file
`resolve_database_path(explicit, &Environment)` picks, in order: the explicit path, `ITIL_DB`, then
`$XDG_DATA_HOME/itil-mngr/itil.db`, then `~/.local/share/itil-mngr/itil.db`. Empty variables count as unset.
`Environment::from_process()` reads the variables; tests build an `Environment` by hand and never touch the default.

## Opening
`Database::open(path)` creates the folder and file, sets a 30 s busy timeout and WAL mode, then migrates.

- **Rule (ADR-009):** migrations are numbered SQL files in `crates/storage/src/migrations/`; the schema version is
  SQLite's `user_version`. To add one: create `000N_name.sql` and append it to `MIGRATIONS` in `migrations.rs`.
- Migrations run in one immediate write transaction that also reads the version, so processes opening the same
  new file apply each migration once. A database newer than the tool is refused (`SchemaTooNew`).

## Numbering
- **Rule (ADR-004):** record numbers are counted per type. `take_next_number(type)` bumps `type_counters` in one
  `INSERT ... ON CONFLICT ... RETURNING` statement, so concurrent processes never share a number.

## Schema (version 1)
`types`, `traits`, `records` (trait fields as JSON in `fields`), `events`, `type_counters`. Nothing writes to the
first four yet.
