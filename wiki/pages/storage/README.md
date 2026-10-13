---
covers: [crates/storage/src/**]
reviewed: 2026-10-13
---
# Storage

The SQLite adapter (`crates/storage`, ADR-009): finding the file, migrating it, numbering per type, and persisting
traits, types, records, links and their event log, and answering record queries. Persisting calls: `persisting/`.
Queries: `query.md`. Changing it safely: `development.md`.

## Finding the file
`resolve_database_path(explicit, &Environment)` picks, in order: the explicit path, `ITIL_DB`, then
`$XDG_DATA_HOME/itil-mngr/itil.db`, then `~/.local/share/itil-mngr/itil.db`. Empty variables count as unset.
`Environment::from_process()` reads the variables; tests build an `Environment` by hand and never touch the default.

## Opening
`Database::open(path)` creates the folder and file, sets a 30 s busy timeout and WAL mode (retried, see
`development.md`), then migrates. `created_file()` says whether that open found no file at the path. It is checked
before SQLite opens the file, so two processes opening one missing file at once may both say true. The CLI does
not use it: it builds a new file under a draft name, loads the pack there and publishes it with a hard link, so a
racing second process finds the file there and opens it (`../cli/pack.md`).

- **Rule (ADR-009):** migrations are numbered SQL files in `crates/storage/src/migrations/`; the schema version is
  SQLite's `user_version`. To add one: create `000N_name.sql` and append it to `MIGRATIONS` in `migrations.rs`.
- Migrations run in one immediate write transaction that also reads the version, so processes opening the same
  new file apply each migration once. A database newer than the tool is refused (`SchemaTooNew`).

## Numbering
- **Rule (ADR-004):** record numbers are counted per type. `take_next_number(type)` bumps `type_counters` in one
  `INSERT ... ON CONFLICT ... RETURNING` statement, so concurrent processes never share a number.

## Schema
Schema version 5; its tables and what each version changed: `schema.md`.

## Settings
Local settings such as who "me" is: `settings.rs`, the `settings` table (`../cli/setup/me.md`).

## Items
| Item | What it covers |
|---|---|
| `persisting/` | Persisting changes: the calls, one transaction per change; records; trait removal and restore |
| `schema.md` | The tables of schema 5, what each version changed, the events that name no record |
| `builtin.md` | Schema 5: built-in modes and value columns, the tables later 0.2 tasks fill |
| `query.md` | Record queries: the kernel's `Query` and its checks |
| `query-sql.md` | The SQL storage runs for a query: field paths, numbers, comparing datetimes |
| `views.md` | Saved views: checks, the `views` table, its events |
| `view-running.md` | Running a view: me, groups, now, the bounds counted after resolving |
| `indexes.md` | Indexes on request: kept in SQLite's schema, named after the field, matching the query's expression |
| `development.md` | Opening a new file from several processes, checks on write, testing concurrency |
