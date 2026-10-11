---
id: ADR-010
title: Records have an opaque unique id; the key (CHG-12) is for people
status: accepted
date: 2026-10-11
deciders: owner (chat, 2026-10-11 — "1. a", on the Leader's option "opaque UUID id plus readable key, adding the uuid crate")
amends: ADR-009 (approved crates)
---
## Context
TSK-006 made a record's id its key (`CHG-12`). That works with one local database, but the central server with sync
through the event log (ADR-009) would see two databases each create a `CHG-12` for different records, and their
events would point at the same id. Fixing that after data exists means rewriting every stored id.

## Decision
- Every record gets an **opaque id**: a UUID generated when the record is created (version 7, so ids sort by creation
  time). The id never changes; events and relations refer to it.
- The **key** (`CHG-12`, prefix + number per type, ADR-004) stays what people type and see. Commands accept a key
  wherever they accept a record; storage resolves it to the id.
- **`uuid`** joins ADR-009's approved crates. It is generated in an adapter (storage or cli), never in the kernel,
  which does no IO; the kernel receives the id like it receives times.
- Existing development databases are migrated (numbered migration); there is no real data yet.

## Trade-offs
- Two identifiers per record; the key alone stays unique within one database. When sync arrives, clashing keys become
  a display question (renumbering), not a data rewrite.
