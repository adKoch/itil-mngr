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

## Schema (version 5)
`types` and `traits` (`name`, `definition` as JSON, in the order added), `records` (text `id` = an opaque UUID
version 7, unique text `key` = `CHG-12`, trait fields as JSON in `fields`), `events` (append-only: `record_id` = the
record's id, `kind`, `payload` = the serialised event, `happened_at`) and `type_counters`. Version 2 re-created
`records` and `events` with text ids; version 3 gave every record a UUID id beside its key and rewrote
`events.record_id` and the ids inside the event payloads (`created` carries the record, with `id` and `key`) to it.
Version 4 added `links` (record ids, unique per triple). Version 5 (0.2) added the built-in columns and the
managed-data tables (`builtin.md`); `scopes`, `users` and `groups` hold each item's JSON, a group's members in
its own JSON (`../cli/setup/directory.md`). A type
`definition` written by 0.1 has no workflow `categories`; no migration adds them: the kernel derives them each time
the row is read (TSK-030, `../metamodel/types-and-records.md`), tested in `tests/state_categories.rs`.
`events.record_id` is NULL for trait and type changes (`trait_added`, `trait_edited`, `type_added`, `type_edited`,
`trait_removed`, `trait_restored`, `builtin_mode_changed`, `scope_added`, `user_added`, `group_added`,
`group_member_added`, `view_added`, `view_removed`).

A migration that must invent ids calls the SQL function `new_record_id()`, which the migrator registers on the
connection (`record_id.rs`; UUIDs are generated only in storage, ADR-010, never in the kernel).

## Settings
Local settings such as who "me" is: `settings.rs`, the `settings` table (`../cli/setup/me.md`).

## Items
| Item | What it covers |
|---|---|
| `persisting/` | Persisting changes: the calls, one transaction per change; records; trait removal and restore |
| `builtin.md` | Schema 5: built-in modes and value columns, the tables later 0.2 tasks fill |
| `query.md` | Record queries: the kernel's `Query` and its checks, the SQL storage runs, comparing datetimes |
| `views.md` | Saved views: the kernel's checks, me, the `views` table and its events |
| `indexes.md` | Indexes on request: kept in SQLite's schema, named after the field, matching the query's expression |
| `development.md` | Opening a new file from several processes, checks on write, testing concurrency |
