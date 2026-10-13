---
id: TSK-038
title: "Me and saved views"
status: submitted
requirement: REQ-002
release: 0.2
branch: task/TSK-038-me-and-views
depends_on: [TSK-036]
scope: [crates/kernel/src/views.rs, crates/kernel/src/views/**, crates/kernel/src/lib.rs, crates/storage/src/views.rs, crates/storage/src/views/**, crates/storage/src/settings*.rs, crates/storage/src/lib.rs, crates/storage/tests/views*.rs, crates/cli/src/commands/views/**, crates/cli/src/commands/records/list.rs, crates/cli/src/commands/records/list/**, crates/cli/src/context.rs, crates/cli/tests/views*.rs, wiki/pages/cli/views.md, wiki/pages/cli/README.md, wiki/pages/metamodel/views.md]
wiki:
  - wiki/pages/storage/README.md   # opening, migrations and the schema for the new tables
  - wiki/pages/cli/types.md   # a type file read as TOML or JSON by extension
  - wiki/pages/cli/errors.md   # file read errors and refusals of a view naming a field
  - wiki/pages/architecture/README.md   # kernel, storage and cli placement
  - wiki/pages/cli/packs.md   # views travel in packs later (TSK-039)
rounds: { review: 0/3, defect: 0/3 }
approved_by: owner (chat, 2026-10-13 — REQ-002 "approved")
---
## Must read

[worker, reviewer]
- wiki/pages/cli/traits.md   # closest model: `add <file>` (TOML, JSON by extension), `list`, `show`, `remove`; unknown keys refused
- wiki/pages/cli/find/list.md   # `record list`, which gains `--view`
- wiki/pages/storage/persisting/records.md   # a change and its event saved in one transaction
- wiki/pages/metamodel/development.md   # ADR-011: unknown keys refused, write/read symmetry for the stored view

[tester]
- wiki/pages/cli/find/list.md   # what `record list` prints and its JSON
- wiki/pages/cli/traits.md   # add/list/show/remove output and exit codes of a managed library

## Goal
A view is a saved query kept in the database and managed like traits, and "me" is known, so `itil record list --view mine` works for whoever runs it (REQ-002 §2.5, §2.6).

## Acceptance criteria
```gherkin
Scenario: A view is added and run
  Given a view file "urgent" (open, priority <= 2, sorted by priority, limit 20)
  When `itil view add urgent.toml` and `itil record list --view urgent` run
  Then the records match the view; `itil view list|show` show it

Scenario: Me
  Given ITIL_USER=adam (or `itil db set me adam`)
  When a view filters on assignee = me
  Then it lists adam's records; without a known me it is refused saying how to set it

Scenario: Checked and kept
  When a view names an unknown field or category
  Then it is refused naming it; views are logged and read back after reopening

Scenario: Removed
  When `itil view remove urgent` runs
  Then it is gone
```

## Constraints
- View files are TOML (JSON by extension), unknown keys refused (ADR-011). `cli.rs`/`commands.rs`: add their
  own lines to scope when needed (ADR-012).
- Crate roots (`lib.rs`): only this task's own lines (ADR-012). Stored data refuses unknown keys and reads back
  what was written (ADR-011). Tests use temporary database files, never the default one.

## Out of scope
- The dashboard and default views (TSK-039).

## Testing notes
- Kernel, storage and binary tests.

## Release notes
- Saved views: `itil view` and `record list --view`.

## Log
- 2026-10-13 Leader: created from REQ-002 (v0.2 plan).
