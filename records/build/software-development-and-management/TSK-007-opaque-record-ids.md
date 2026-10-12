---
id: TSK-007
title: Opaque record ids
status: completed
requirement: REQ-001
release: 0.1
branch: task/TSK-007-record-ids
depends_on: []
scope: [crates/kernel/src/records.rs, crates/kernel/src/records/**, crates/storage/**, Cargo.toml, Cargo.lock, wiki/pages/storage/**, wiki/pages/metamodel/types-and-records.md]
wiki:
  - wiki/pages/metamodel/development.md   # write/read symmetry and unknown keys: a migrated or new column must obey both
  - wiki/pages/development/rust.md   # shared Cargo.toml and Cargo.lock: dependency lines only; approved crate list
  - wiki/pages/glossary/metamodel.md   # terms: key, prefix, event log
rounds: { review: 1/3, defect: 0/3 }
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
- 2026-10-11 Leader: worker submission @ af26086 + f7456c4. Leader decisions: the two-line acceptance edit (`.id` →
  `.key`) and the rusqlite `functions` feature accepted. Wiki lines (worker):
  Wiki: must-read wiki/pages/storage/README.md — migrations are numbered SQL files appended to `MIGRATIONS`, and the schema version is `user_version`
  Wiki: must-read wiki/pages/metamodel/types-and-records.md — the kernel is given its key and times, and `Record` refuses unknown keys when read, so `key` had to be a declared field
  Wiki: must-read wiki/pages/architecture/README.md — ids are generated in the adapter, never in the kernel
  Wiki: must-read wiki/pages/storage/development.md — migrations run in one immediate transaction, so processes opening one new file apply each migration once; the function is registered before that transaction
  Wiki: read wiki/pages/metamodel/development.md, wiki/pages/development/rust.md, wiki/pages/glossary/metamodel.md
  Wiki: updated wiki/pages/storage/README.md (schema 3, the `new_record_id()` function, key-or-id lookup)
  Wiki: updated wiki/pages/metamodel/types-and-records.md (id and key on Record)
- 2026-10-11 Leader: review round 1 — CHANGES REQUESTED: (blocking) two new wiki lines over 120 characters (branch cut
  before TSK-014). Wiki lines (reviewer):
  Wiki: must-read wiki/pages/storage/README.md — to add a migration, create `000N_name.sql` and append it to `MIGRATIONS`; the version is `user_version` (0003 follows this)
  Wiki: must-read wiki/pages/metamodel/types-and-records.md — `Record` refuses unknown keys when read, so old `created` payloads must gain `key` in the migration (0003 does this with `json_set`)
  Wiki: must-read wiki/pages/architecture/README.md — the kernel depends on no IO-capable crate; checked that `uuid` is absent from `cargo tree -p kernel`
  Wiki: must-read wiki/pages/storage/development.md — concurrency tests are looped before they are trusted; looped the two that open one new file from two connections or processes, 25 times each
  Wiki: read wiki/pages/metamodel/development.md, wiki/pages/development/rust.md, wiki/pages/glossary/metamodel.md
  Wiki: missing glossary term for the record "id" next to "prefix and key" (ADR-010); note for the librarian in /home/adam/projects/itil-mngr/agents/reviewer/record-id-and-key.md (uncommitted). The note also says that branches cut before TSK-014 pass a wiki check that has no line limit.
- 2026-10-11 Leader: worker resubmission @ df35c27 (merge of release/0.1, fixes, cli tests expect schema 3 —
  accepted). Wiki lines (worker):
  Wiki: updated wiki/pages/storage/README.md and wiki/pages/metamodel/types-and-records.md (re-wrap only)
- 2026-10-11 Leader: review round 2 — PASS. Wiki lines (reviewer):
  Wiki: must-read wiki/pages/storage/README.md — schema 3 and the key-or-id lookup are described, and lines now keep the 120-character limit
  Wiki: must-read wiki/pages/metamodel/types-and-records.md — `Record` refuses unknown keys, so `key` is a declared field; this matches TSK-008's reserved base field names
  Wiki: must-read wiki/pages/architecture/README.md — the kernel takes no IO-capable dependency; `uuid` is still only in storage
  Wiki: must-read wiki/pages/storage/development.md — concurrency tests are looped before they are trusted; looped again after the merge, 10 times each
  Wiki: read wiki/pages/cli/README.md, wiki/pages/metamodel/fields-and-traits.md (reserved names)
  Wiki: missing the glossary term for the record id, as noted in round 1. The note is still in /home/adam/projects/itil-mngr/agents/reviewer/record-id-and-key.md (uncommitted).
- 2026-10-11 Leader: merged into release/0.1.
