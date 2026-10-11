---
id: TSK-004
title: "Storage: the database file, migrations, per-type numbering"
status: submitted
requirement: REQ-001
release: 0.1
branch: task/TSK-004-database-file
depends_on: [TSK-001]
scope: [crates/storage/**, Cargo.toml, Cargo.lock, wiki/pages/storage/**, wiki/pages/README.md]
wiki:
  - wiki/pages/metamodel/README.md   # the per-type number and key rule (ADR-004)
  - wiki/pages/testing/README.md   # what to test and how
rounds: { review: 0/3 }
approved_by: owner (chat, 2026-10-11 — "All sound good, proceed")
---
## Must read
[worker, reviewer]
- wiki/pages/architecture/README.md   # storage is an adapter; what the kernel must not depend on

## Goal
The storage crate opens the right SQLite file, brings its schema up to date, stays safe when several `itil`
processes use it at once, and hands out record numbers per type — the base every persisted record needs (ADR-009).

## Acceptance criteria
```gherkin
Scenario: The database is found
  Given no --db and no ITIL_DB
  Then the database path is ~/.local/share/itil-mngr/itil.db (XDG_DATA_HOME respected when set)
  And an explicit path, or ITIL_DB, takes precedence, the explicit path first

Scenario: A new database is created and migrated
  Given a path where no file exists
  When storage opens it
  Then the file and its folder are created and the schema is at the latest version

Scenario: An old database is migrated
  Given a database at an earlier schema version
  When storage opens it
  Then the missing migrations are applied in order, once

Scenario: Numbers are counted per type
  Given types "incident" and "change" with no records
  When numbers are taken for incident, incident, change
  Then they are 1, 2 and 1

Scenario: Concurrent processes do not collide
  Given two processes taking 100 incident numbers each from the same file
  Then all 200 numbers are distinct and no process fails on a locked database
```

## Constraints
- rusqlite with SQLite bundled, WAL mode, a busy timeout; migrations as numbered SQL (ADR-009).
- The schema created here may already hold the tables later tasks need (records, traits, types, events), but no
  behaviour beyond opening, migrating and numbering.
- Tests use temporary files, never the default path.
- Crate versions go in the root `Cargo.toml` `[workspace.dependencies]` (wiki rust.md); the root `Cargo.toml` and
  `Cargo.lock` are shared with the task running at the same time: change only dependency lines there; on a merge
  conflict keep both sides' crates and regenerate the lock.

## Out of scope
- Persisting traits, types, records and events (TSK-006); CLI flags (M2).

## Testing notes
- Integration tests in the storage crate with tempfile; the concurrency scenario with threads or child processes,
  each with its own connection.

## Release notes
- A local SQLite database, found and migrated automatically, safe for several processes at once.

## Log
- 2026-10-11 Leader: created from REQ-001 §2.9 and ADR-009.
- 2026-10-11 Leader: root Cargo.toml added to scope; TSK-001 put crate versions in [workspace.dependencies].
