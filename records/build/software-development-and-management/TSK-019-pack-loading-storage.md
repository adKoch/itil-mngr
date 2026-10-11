---
id: TSK-019
title: "Storage: base traits and a pack loaded in one transaction"
status: completed
requirement: REQ-001
release: 0.1
branch: task/TSK-019-pack-loading-storage
depends_on: []
scope: [crates/storage/src/schema_changes.rs, crates/storage/src/database.rs, crates/storage/src/pack_loading.rs, crates/storage/src/lib.rs, crates/storage/tests/pack_loading*.rs, wiki/pages/storage/persisting.md, wiki/pages/storage/README.md]
wiki:
  - wiki/pages/storage/README.md   # Database::open, schema, where a fresh file is created
  - wiki/pages/architecture/README.md   # kernel validates, storage persists, the cli loads the pack
  - wiki/pages/development/rust.md   # crate roots (ADR-012), storage tests
rounds: { review: 1/3, defect: 0/3 }
approved_by: owner (chat, 2026-10-11 — M3 plan "ok", questions 1 (a) and 2)
---
## Must read
[worker, reviewer]
- wiki/pages/storage/persisting.md   # closest model: changes and events in one immediate transaction
- wiki/pages/metamodel/fields-and-traits.md   # base traits, `TraitLibrary::add_base`, why base traits are fixed
- wiki/pages/metamodel/types-and-records.md   # the type catalog a pack's types go into
- wiki/pages/storage/development.md   # checks on write and on read; testing storage

[tester]
- wiki/pages/testing/README.md   # storage tests on temporary database files
- wiki/pages/storage/README.md   # what to observe: open, reopen, the stored library and catalog

## Goal
Storage can load a set of base traits and types into a database in one step, and tells its caller whether opening
created the file, so the CLI can give every new database the ITIL pack (REQ-001 §2.7; the CLI part is TSK-024).

## Acceptance criteria
```gherkin
Scenario: A pack is loaded
  Given a new database
  When a set of base traits and types is loaded
  Then the library lists the traits as base and the catalog holds the types, also after the database is reopened
  And each trait and type has its event in the log

Scenario: A refused pack changes nothing
  When a set holding one invalid type, or a key already present, is loaded
  Then it is refused naming it, and no trait or type from the set is added

Scenario: Base traits stay fixed
  Given a loaded base trait
  When it is edited or removed through storage
  Then it is refused naming it as a base trait

Scenario: Opening says whether it created the file
  When a database is opened at a path with no file
  Then the caller learns the file was created; opening it again says it was not
```

## Constraints
- The kernel validates (`TraitLibrary::add_base`, `TypeCatalog::add`); storage writes in one immediate transaction.
- Crate roots (`lib.rs`): only this task's own lines (ADR-012). Existing calls keep working.

## Out of scope
- The pack's content and the CLI (TSK-024).

## Testing notes
- Storage integration tests on temporary database files.

## Release notes
- (with TSK-024) New databases start with the ITIL pack.

## Log
- 2026-10-11 Leader: split from the first TSK-019 (now TSK-024) after the librarian flagged it as too large; this is
  the storage part. References taken from the librarian's batch for the whole task, narrowed to storage.
- 2026-10-11 Leader: dispatched on its branch @ 745b854.
- 2026-10-11 Leader: worker submission @ 4b01dfd (scope kept). Wiki lines (worker):
  Wiki: must-read wiki/pages/storage/persisting.md — every change is written with its events in one immediate transaction, and a refusal rolls back so nothing is left
  Wiki: must-read wiki/pages/metamodel/fields-and-traits.md — `add_base` accepts base traits; edits and removals of a base trait are refused ("base traits are fixed")
  Wiki: must-read wiki/pages/metamodel/types-and-records.md — `TypeCatalog::add(type, &library)` refuses a repeated key, an empty workflow and so on, and not every refusal names the type
  Wiki: must-read wiki/pages/storage/development.md — whatever the kernel checks on read must also be checked on write (so trait fields are checked against the catalog too)
  Wiki: read wiki/pages/storage/README.md, wiki/pages/architecture/README.md, wiki/pages/development/rust.md
  Wiki: updated wiki/pages/storage/persisting.md — Packs bullet: load_pack, PackError, why it runs its own transaction, base traits fixed
  Wiki: updated wiki/pages/storage/README.md — Opening: created_file() and its race when two processes open at once
- 2026-10-11 Leader: review round 1 — PASS. Finding 1 (a first open interrupted before the pack loads leaves a
  file without the pack, and `created_file()` is false from then on) → constraint added to TSK-024. Nitpicks 2, 3
  left. Wiki lines (reviewer):
  Wiki: must-read wiki/pages/storage/persisting.md — changes and their events go in one immediate transaction; a refusal rolls back, leaving no row or event. I checked that `load_pack` keeps this with its own transaction and the event-count assertions.
  Wiki: must-read wiki/pages/metamodel/fields-and-traits.md — `add_base` stores a trait as base whatever its origin, and every edit or removal of a base trait is refused ("base traits are fixed"). I used this to check the base-trait tests.
  Wiki: must-read wiki/pages/metamodel/types-and-records.md — a pack's types go into the type catalog through `TypeCatalog::add`, which checks them against the library. I checked that `add_types` calls it after all traits are added.
  Wiki: must-read wiki/pages/storage/development.md — "Checks on write": a rule the kernel checks on read must also be checked on write. I checked that the pack path calls `check_trait_fields` just as `add_trait` does.
  Wiki: also used .claude/rules/clean-code.md (ADR-008: function length, step-down order, comments say why), wiki/pages/storage/README.md
  Wiki: missing — nothing says what happens to a file whose first open created it but whose pack never loaded (finding 1)
- 2026-10-11 Leader: merged into release/0.1; `scripts/check.sh` all groups pass.
