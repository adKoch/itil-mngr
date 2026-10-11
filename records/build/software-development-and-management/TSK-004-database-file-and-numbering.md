---
id: TSK-004
title: "Storage: the database file, migrations, per-type numbering"
status: completed
requirement: REQ-001
release: 0.1
branch: task/TSK-004-database-file
depends_on: [TSK-001]
scope: [crates/storage/**, Cargo.toml, Cargo.lock, wiki/pages/storage/**, wiki/pages/README.md]
wiki:
  - wiki/pages/metamodel/README.md   # the per-type number and key rule (ADR-004)
  - wiki/pages/testing/README.md   # what to test and how
rounds: { review: 1/3 }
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
- 2026-10-11 Leader: worker submission @ b2f604c. Wiki lines (worker):
  Wiki: must-read wiki/pages/architecture/README.md — storage is an adapter that the kernel must not depend on; I added no kernel import and no rusqlite in the kernel
  Wiki: read wiki/pages/metamodel/README.md (the per-type number rule, ADR-004), wiki/pages/testing/README.md (test the risky logic; tests in child modules), wiki/pages/development/rust.md (versions in workspace.dependencies, tests in `tests.rs`)
  Wiki: created wiki/pages/storage/README.md (finding the file, opening, migrations, numbering, schema v1)
  Wiki: updated wiki/pages/README.md (index line for storage/)
- 2026-10-11 Leader: review round 1 — CHANGES REQUESTED: (blocking) two processes opening a new file at once failed on
  the WAL pragma ("database is locked", busy timeout not applied); (blocking) the concurrency test passed by chance.
  Wiki lines (reviewer):
  Wiki: must-read wiki/pages/architecture/README.md — storage is an adapter, and the kernel may depend on neither another workspace crate nor rusqlite. I checked this holds. The page's "crates are empty shells" line is now stale (item 6).
  Wiki: read wiki/pages/metamodel/README.md (ADR-004: a number counted per type, key derived), wiki/pages/testing/README.md, wiki/pages/development/rust.md (the approved crate list, tests in `tests.rs`), wiki/guidelines.md
  Wiki: also used records/design/architecture-management/ADR-009-rust-sqlite-cli-local-first.md (WAL, busy timeout, numbered SQL, approved crates)
  Wiki: missing: how to set WAL safely when several processes open a new file, and that concurrency tests must be run in a loop before they are trusted. Note for the librarian: /home/adam/projects/itil-mngr/agents/reviewer/sqlite-wal-concurrent-open.md (uncommitted)
- 2026-10-11 Leader: worker resubmission @ c4fc5f8 (WAL switch retried on busy until the deadline; test races 30 new
  files). Wiki lines (worker):
  Wiki: must-read wiki/pages/architecture/README.md — storage is an adapter and the kernel must not depend on it; unchanged
  Wiki: none changed in this round
- 2026-10-11 Leader: review round 2 — PASS (0 failures in 55 multi-process rounds). Wiki lines (reviewer):
  Wiki: must-read wiki/pages/architecture/README.md — storage is an adapter, and the kernel depends on neither it nor rusqlite. Round 1 still holds to that.
  Wiki: read wiki/pages/testing/README.md (the 300 s group budget, used for item 3), wiki/pages/development/rust.md
  Wiki: missing: setting WAL safely when several processes open a new file (proposed for wiki/pages/storage/ in the note above)
- 2026-10-11 Leader: merged into release/0.1; Cargo.lock conflict with TSK-002 resolved by regenerating from the
  merged Cargo.toml. Non-blocking left: the concurrency test takes ~10 s (could be trimmed); wiki items for the
  librarian (architecture "empty shells", pages/README still says python.md and "Planned" metamodel, storage/ placed
  among cross-cutting pages).
