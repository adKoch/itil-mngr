---
covers: [crates/storage/src/migrations/**, crates/storage/src/migrations.rs, crates/storage/src/record_id.rs]
reviewed: 2026-10-13
---
# The schema

Split from `README.md` (the migrations rule and how the file is opened are there).

## Tables (schema version 5)
`types` and `traits` (`name`, `definition` as JSON, in the order added), `records` (text `id` = an opaque UUID
version 7, unique text `key` = `CHG-12`, trait fields as JSON in `fields`), `events` (append-only: `record_id` = the
record's id, `kind`, `payload` = the serialised event, `happened_at`) and `type_counters`. Version 2 re-created
`records` and `events` with text ids; version 3 gave every record a UUID id beside its key and rewrote
`events.record_id` and the ids inside the event payloads (`created` carries the record, with `id` and `key`) to it.
Version 4 added `links` (record ids, unique per triple). Version 5 (0.2) added the built-in columns and the
managed-data tables (`builtin.md`); `scopes`, `users` and `groups` hold each item's JSON, a group's members in
its own JSON (`../cli/setup/directory.md`). A type
`definition` written by 0.1 has no workflow `categories`; no migration adds them: the kernel derives them each time
the row is read (TSK-030, `../metamodel/types/type-example.md`), tested in `tests/state_categories.rs`.
`events.record_id` is NULL for trait and type changes (`trait_added`, `trait_edited`, `type_added`, `type_edited`,
`trait_removed`, `trait_restored`, `builtin_mode_changed`, `scope_added`, `user_added`, `group_added`,
`group_member_added`, `view_added`, `view_removed`).

A migration that must invent ids calls the SQL function `new_record_id()`, which the migrator registers on the
connection (`record_id.rs`; UUIDs are generated only in storage, ADR-010, never in the kernel).

