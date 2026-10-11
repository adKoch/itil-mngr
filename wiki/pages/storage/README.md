---
covers: [crates/storage/**]
reviewed: 2026-10-11
---
# Storage

The SQLite adapter (`crates/storage`, ADR-009): finding the file, migrating it, numbering per type, and persisting
traits, types and records with their event log. Changing it safely: `development.md`.

## Finding the file
`resolve_database_path(explicit, &Environment)` picks, in order: the explicit path, `ITIL_DB`, then
`$XDG_DATA_HOME/itil-mngr/itil.db`, then `~/.local/share/itil-mngr/itil.db`. Empty variables count as unset.
`Environment::from_process()` reads the variables; tests build an `Environment` by hand and never touch the default.

## Opening
`Database::open(path)` creates the folder and file, sets a 30 s busy timeout and WAL mode (retried, see
`development.md`), then migrates.

- **Rule (ADR-009):** migrations are numbered SQL files in `crates/storage/src/migrations/`; the schema version is
  SQLite's `user_version`. To add one: create `000N_name.sql` and append it to `MIGRATIONS` in `migrations.rs`.
- Migrations run in one immediate write transaction that also reads the version, so processes opening the same
  new file apply each migration once. A database newer than the tool is refused (`SchemaTooNew`).

## Numbering
- **Rule (ADR-004):** record numbers are counted per type. `take_next_number(type)` bumps `type_counters` in one
  `INSERT ... ON CONFLICT ... RETURNING` statement, so concurrent processes never share a number.

## Schema (version 4)
`types` and `traits` (`name`, `definition` as JSON, in the order added), `records` (text `id` = an opaque UUID
version 7, unique text `key` = `CHG-12`, trait fields as JSON in `fields`), `events` (append-only: `record_id` = the
record's id, `kind`, `payload` = the serialised event, `happened_at`) and `type_counters`. Version 2 re-created
`records` and `events` with text ids; version 3 gave every record a UUID id beside its key and rewrote
`events.record_id` and the ids inside the event payloads (`created` carries the record, with `id` and `key`) to it.
Version 4 added `links` (record ids, unique per triple).
`events.record_id` is NULL for trait and type changes (`trait_added`, `trait_edited`, `type_added`, `trait_removed`).

A migration that must invent ids calls the SQL function `new_record_id()`, which the migrator registers on the
connection (`record_id.rs`; UUIDs are generated only in storage, ADR-010, never in the kernel).

## Persisting changes
Storage never validates: each `Database` method loads the library and catalog (re-added through the kernel, so what is
read is checked again; stored JSON with unknown keys is refused), asks the kernel to accept the change and only then
writes the result and its events in **one immediate transaction** (`Database::write`; a refusal rolls back, so no row,
event or taken number is left). Times (`at`) are given by the caller.

- Every accepted change appends its event(s) in the same transaction as the change (ADR-006).
- Traits and types: `add_trait` (origin decides base or custom), `edit_trait`, `add_type`, `trait_library`,
  `type_catalog`.
- Records: `create_record(type, NewRecord, at)` takes the number from `type_counters`, generates the UUID id and lets
  the kernel derive the key (`CHG-12`); `change_field`, `move_record`, `record` and `events_of` (oldest first) take the
  key or the id, and an unknown one is refused naming it (`UnknownRecord`). Events always refer to the id.
- Links: `add_link`, `remove_link`, `links_of`, `link_events_of`; see `../metamodel/relations.md`.
- Removal: `plan_trait_removal(key)` returns a `RemovalImpact` (the kernel's `RemovalPlan` with types, fields and the
  `required_on` rules, plus `records_holding_values` per type); `remove_trait(key, at)` removes the trait, detaches it
  from its types and their rules, clears the fields and logs one `field_cleared` event per cleared value (with the
  record, trait and old value) plus a `trait_removed` entry holding the trait and the plan. Undo (M3) reads these.


## Items
| Item | What it covers |
|---|---|
| `development.md` | Opening a new file from several processes, checks on write, testing concurrency |
