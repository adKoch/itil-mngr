---
covers: [crates/storage/src/database.rs, crates/storage/src/transaction.rs]
reviewed: 2026-10-12
---
# Changing the storage adapter

Practice found in the reviews of TSK-004 and TSK-006. It is description; the rules are in `README.md` and ADR-009.

## Setting WAL when several processes open a new file
`PRAGMA journal_mode = WAL` fails at once with SQLITE_BUSY ("database is locked") when another connection has the
same new file open in rollback mode; the busy timeout does not apply to it. Two processes opening one new file
failed in 19 of 40 runs, while 8 processes on a file already in WAL failed in 0 of 10. `Database::open` therefore
retries the pragma on SQLITE_BUSY every 5 ms up to the 30 s busy deadline (`enable_write_ahead_log`); afterwards
2 processes failed 0 of 40 runs and 8 processes 0 of 15. Any other setting that needs a lock on a new file gets the
same care.

## Checks on write
Each method re-adds stored definitions through the kernel, so a rule the kernel checks when it reads data back
must also be checked when that data is written, or one accepted change can make the database unloadable. Examples
and the trait-field case: `../metamodel/development.md`. A test that writes the clashing change and then loads the
catalog finds it.

## Migrations
A migration that re-creates a table through `ALTER TABLE ... RENAME` must first drop the old table's indexes: they
keep their names and would clash with the new table's (`0003` drops `events_by_record` first).
Since 0.2 `records` may also hold indexes the owner asked for (`records_by_field_*`, `indexes.md`), whose names no
migration knows: one that re-creates `records` reads them from `sqlite_schema` and creates them again.
A migration that adds columns breaks every SQL that fills a table without naming its columns
(`INSERT INTO records SELECT ...` in `tests/trait_restore.rs` failed at `0005`); such SQL names its columns.

## Testing
Concurrency tests (threads, several processes) are run in a loop before they are trusted
(`../testing/README.md`). A scratch crate with its own `[workspace]` and `storage = { path = ... }` can probe the
API without touching tracked files; its database files are relative to that folder.
