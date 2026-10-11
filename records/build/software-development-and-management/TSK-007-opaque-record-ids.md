---
id: TSK-007
title: Opaque record ids
status: submitted
requirement: REQ-001
release: 0.1
branch: task/TSK-007-record-ids
depends_on: []
scope: [crates/kernel/src/records.rs, crates/kernel/src/records/**, crates/storage/**, Cargo.toml, Cargo.lock, wiki/pages/storage/**, wiki/pages/metamodel/types-and-records.md]
wiki:
  - wiki/pages/metamodel/development.md   # write/read symmetry and unknown keys: a migrated or new column must obey both
  - wiki/pages/development/rust.md   # shared Cargo.toml and Cargo.lock: dependency lines only; approved crate list
  - wiki/pages/glossary/metamodel.md   # terms: key, prefix, event log
rounds: { review: 0/3, defect: 0/3 }
approved_by: owner (chat, 2026-10-11 — "1. a"; M2 scope "3. ok")
---
## Must read
[worker, reviewer]
- wiki/pages/storage/README.md   # closest model: migrations (add 000N_name.sql), schema 2 text ids, events by record id
- wiki/pages/metamodel/types-and-records.md   # the record type and how the kernel is given its key and times
- wiki/pages/architecture/README.md   # ids are generated in the adapter, never in the kernel (ADR-008 dependency rule)
- wiki/pages/storage/development.md   # opening a new file from several processes: the migration runs there

[tester]
- wiki/pages/testing/README.md   # temporary databases, concurrency tests, the acceptance layer
- wiki/pages/storage/README.md   # what to observe: reopen, migrate, read by key and by id

## Goal
Every record has an opaque, never-changing id (a UUID) next to its key `CHG-12`, and events refer to the id, so a
later sync between databases needs no rewrite of stored ids (ADR-010).

## Acceptance criteria
```gherkin
Scenario: A new record gets an id and a key
  Given the type "change" (prefix CHG) and no records
  When a record is created
  Then it has a UUID version 7 id and the key "CHG-1", and both read back after reopening the database

Scenario: A record is found by key or by id
  Given the record CHG-1
  Then reading it by "CHG-1" and reading it by its id return the same record
  And an unknown key or id is refused naming it

Scenario: Events refer to the id
  Given CHG-1 was created, changed and moved
  Then each of its events refers to its id, and reading the events by key or by id returns the same three

Scenario: A database of schema 2 is migrated
  Given a database written at schema version 2 with records and events
  When it is opened
  Then every record keeps its key and gets an id, its events refer to that id, and nothing else changes

Scenario: The kernel generates no ids
  Given the workspace
  Then `uuid` is not a dependency of kernel; the kernel receives the id like it receives times
```

## Constraints
- ADR-010: UUID v7, generated in storage (an adapter), never in the kernel. `uuid` is on ADR-009's approved list.
- The migration is the next numbered migration; development databases have no real data.
- Only the records part of the kernel is in scope (TSK-008 changes traits and types at the same time). The root
  `Cargo.toml` and `Cargo.lock` are shared: change only dependency lines; on a merge conflict keep both sides' crates
  and regenerate the lock.

## Out of scope
- CLI (TSK-009, TSK-012), relations (TSK-013).

## Testing notes
- Storage integration tests with temporary files; the migration test builds a schema-2 file first.

## Release notes
- Records carry a permanent unique id beside their readable key.

## Log
- 2026-10-11 Leader: created from ADR-010.
