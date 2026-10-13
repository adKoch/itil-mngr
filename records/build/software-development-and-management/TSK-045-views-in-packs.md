---
id: TSK-045
title: "Views in pack export and import"
status: working
requirement: REQ-002
release: 0.2
branch: task/TSK-045-views-in-packs
depends_on: [TSK-038, TSK-039]
scope: [crates/cli/src/commands/packs/**, crates/cli/tests/packs*.rs, crates/storage/src/pack_import.rs, crates/storage/src/pack_loading.rs, crates/storage/tests/import*.rs, wiki/pages/cli/packs.md, wiki/pages/metamodel/writing-a-pack.md, wiki/pages/storage/query.md, crates/storage/tests/pack_loading*.rs, crates/storage/src/views.rs, crates/cli/src/pack.rs, crates/cli/src/pack/**, wiki/pages/storage/views.md, wiki/pages/cli/pack.md]
wiki:
  - wiki/pages/metamodel/development.md   # ADR-011: views read from a file refuse unknown keys
  - wiki/pages/cli/errors.md   # how an import refusal names the item
  - wiki/pages/storage/README.md   # the views table made by TSK-042
  - wiki/pages/testing/acceptance.md   # acceptance tests of pack export and import
  - wiki/pages/cli/pack.md   # the pack's compiled-in files, which TSK-039 gives views
  - wiki/pages/storage/query.md   # a view holds a query, whose form the import checks
  - wiki/pages/storage/builtin.md   # the `views` table and its columns
rounds: { review: 0/3, defect: 0/3 }
approved_by: owner (chat, 2026-10-13 — REQ-002 "approved")
---
## Must read
[worker, reviewer]
- wiki/pages/cli/packs.md   # closest model: export and import, the file form, conflicts and the one transaction
- wiki/pages/metamodel/writing-a-pack.md   # the pack file parts and what makes the import refuse it
- wiki/pages/storage/persisting/README.md   # `load_pack`, `PackError` and the one-transaction rule
[tester]
- wiki/pages/cli/packs.md   # what export and import print, exit codes
- wiki/pages/cli/find/list.md   # list output and JSON, to compare both databases

## Goal
Views travel with traits and types, so a team shares its dashboard setup through a pack file (REQ-002 §2.6).

## Acceptance criteria
```gherkin
Scenario: Export includes views
  When `itil pack export setup.toml` runs on a database with views
  Then the file holds every view in the pack's TOML form

Scenario: Import adds views
  When the file is imported into an empty database
  Then `itil view list --json` gives the same in both; an identical view is unchanged

Scenario: Conflicts
  When a view key is in use with other content, or a view names a field the database lacks
  Then the import is refused naming it and nothing is written
```

## Constraints
- One transaction, as for traits and types.
- Crate roots (`lib.rs`): only this task's own lines (ADR-012). Stored data refuses unknown keys and reads back
  what was written (ADR-011). Tests use temporary database files, never the default one.

## Out of scope
- Default views in the pack (TSK-039).

## Testing notes
- Binary and storage tests.

## Release notes
- Pack files carry views.

## Log
- 2026-10-13 Leader: created from REQ-002 (v0.2 plan).
- 2026-10-13 Leader: changed after the librarian's references batch @ 095c2c4 (scope, dependencies or criteria).
- 2026-10-13 Leader: scope adds wiki/pages/storage/query.md (librarian @ 0019d95).
- 2026-10-13 Leader: scope adds crates/storage/tests/pack_loading*.rs, crates/storage/src/views.rs,
  crates/cli/src/pack.rs, crates/cli/src/pack/**, wiki/pages/storage/views.md, wiki/pages/cli/pack.md (`storage::Pack`
  is built there and TSK-039 adds the default views beside it). Dispatched (wave 8) after TSK-039 merged.
- 2026-10-13 Leader: worker submission @ e8c9bae (outside scope under ADR-012: wiki/pages/storage/persisting/README.md,
  wiki/pages/cli/README.md). Leader: `storage::Pack` kept unchanged (views passed beside it,
  `import_pack_with_views`) — accepted; no scope change. Wiki lines (worker):
  Wiki: must-read wiki/pages/cli/packs.md — a key in use with other content or named twice is an ImportConflict; every item is checked and any conflict writes nothing in the one immediate transaction (applied to views)
  Wiki: must-read wiki/pages/metamodel/writing-a-pack.md — the pack file is the kernel's serde form, which refuses unknown keys (ADR-011); views follow traits then types as `[[views]]`
  Wiki: must-read wiki/pages/storage/persisting/README.md — an import runs its own transaction rather than `Database::write`, whose body can only fail with a StorageError that cannot list conflicts
  Wiki: also used wiki/pages/storage/views.md, wiki/pages/cli/pack.md, wiki/guidelines.md
  Wiki: updated wiki/pages/cli/packs.md, wiki/pages/metamodel/writing-a-pack.md (view part and a tried example), wiki/pages/storage/views.md, wiki/pages/cli/pack.md
  Wiki: updated wiki/pages/storage/persisting/README.md, wiki/pages/cli/README.md (outside scope, made untrue by the change; ADR-012)
