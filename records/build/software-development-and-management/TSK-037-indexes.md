---
id: TSK-037
title: "Indexes on request"
status: completed
requirement: REQ-002
release: 0.2
branch: task/TSK-037-indexes
depends_on: [TSK-031]
scope: [crates/storage/src/query/selection/condition.rs, crates/storage/src/query/tests.rs, wiki/pages/storage/query.md, crates/storage/src/indexes.rs, crates/storage/src/indexes/**, crates/storage/src/lib.rs, crates/storage/tests/indexes*.rs, crates/cli/src/commands/indexes/**, crates/cli/tests/indexes*.rs, wiki/pages/storage/indexes.md, wiki/pages/storage/README.md, wiki/pages/cli/setup/indexes.md, wiki/pages/cli/setup/README.md, wiki/pages/storage/development.md, crates/cli/src/cli.rs, crates/cli/src/commands.rs]
wiki:
  - wiki/pages/storage/persisting/records.md   # the query that should use an index (TSK-031)
  - wiki/pages/cli/traits.md   # list/add/remove output for a managed library
  - wiki/pages/cli/README.md   # the group registers in the command list
  - wiki/pages/architecture/README.md   # kernel, storage, cli placement
  - wiki/pages/testing/README.md   # Timing tests, for the query plan test
rounds: { review: 1/3, defect: 0/3 }
approved_by: owner (chat, 2026-10-13 — REQ-002 "approved")
---
## Must read

[worker, reviewer]
- wiki/pages/storage/README.md   # closest model: migrations and the schema; the built-in columns are indexed by 0005
- wiki/pages/storage/development.md   # a migration that re-creates a table must drop its indexes first
- wiki/pages/cli/commands.md   # laying out a command group and its tests; `cli.rs` and `commands.rs`
- wiki/pages/metamodel/fields-and-traits.md   # the kernel knows a field by its name; names are unique

[tester]
- wiki/pages/cli/traits.md   # list/add/remove output and exit codes of a managed library
- wiki/pages/cli/errors.md   # the refusals the commands print

## Goal
Any field — also of a custom trait — can be indexed on request, so queries on it stay fast as records grow (REQ-002 §2.3).

## Acceptance criteria
```gherkin
Scenario: An index is added
  When `itil index add configuration_item` runs
  Then `itil index list` shows it, it is kept after reopening, and a query on that field uses it

Scenario: Unknown or repeated
  When the field is unknown or already indexed
  Then it is refused naming it

Scenario: Removed
  When `itil index remove configuration_item` runs
  Then it is gone; queries still work

Scenario: Built-ins are indexed
  Then the built-in traits' columns are indexed without a command and listed as such
```

## Constraints
- Index names and SQL come from the field name only after the kernel knows the field; no text from input in SQL
  without a check. `cli.rs`/`commands.rs`: add their own lines to scope when needed (ADR-012).
- Crate roots (`lib.rs`): only this task's own lines (ADR-012). Stored data refuses unknown keys and reads back
  what was written (ADR-011). Tests use temporary database files, never the default one.

## Out of scope
- Indexes on several fields at once.

## Testing notes
- Storage tests (query plan), binary tests.

## Release notes
- `itil index add|list|remove` keep chosen fields fast.

## Log
- 2026-10-13 Leader: created from REQ-002 (v0.2 plan).
- 2026-10-13 Leader: dispatched after TSK-031.
- 2026-10-13 Leader: dispatched after TSK-031.
- 2026-10-13 Leader: worker Exception @ c40e083 (an expression index cannot match a bound JSON path) — option 1:
  storage query/selection/condition.rs, query/tests.rs and wiki storage/query.md added to scope. The field name may
  appear as a literal path only after the kernel's plan accepted it, with quotes escaped; TSK-046 will also restrict
  field-name characters. No running task touches these files.
- 2026-10-13 Leader: worker submission @ d2213e1 (on c40e083 and merge 770c846). Decision: adding or removing an
  index logs no event (it changes no record or definition). Wiki lines (worker):
  Wiki: must-read wiki/pages/storage/README.md — 0005 is the one migration of 0.2 and indexes the built-in columns, so requested indexes live in SQLite's schema, not a new migration
  Wiki: must-read wiki/pages/storage/development.md — a migration re-creating a table must drop its indexes first; extended: the owner's indexes must be re-created from sqlite_schema
  Wiki: must-read wiki/pages/cli/commands.md — a group in commands/<group>/mod.rs with its own `use` line in cli.rs; refusals via Failure::rejected (exit code 1)
  Wiki: must-read wiki/pages/metamodel/fields-and-traits.md — field names are unique across traits and types, so one index per field name
  Wiki: also used wiki/pages/storage/query.md, wiki/pages/storage/builtin.md, wiki/pages/cli/traits.md, wiki/pages/cli/setup/directory.md, wiki/pages/development/reviewing.md
  Wiki: created wiki/pages/storage/indexes.md, wiki/pages/cli/setup/indexes.md
  Wiki: updated wiki/pages/storage/README.md, wiki/pages/cli/setup/README.md, wiki/pages/storage/development.md, wiki/pages/storage/query.md (in scope by the Leader's decision)
- 2026-10-13 Leader: review round 1 — PASS (SQL probed with injection-shaped field names). A NUL in a field name makes
  a query fail (not an injection) → covered by TSK-046's character rule. Wiki lines (reviewer):
  Wiki: must-read wiki/pages/storage/README.md — 0005 indexes the built-in columns as `records_by_<column>`, which `read_indexes` relies on to list them as built-in
  Wiki: must-read wiki/pages/storage/development.md — a migration re-creating a table must drop its indexes first; the change adds that requested `records_by_field_*` indexes must be re-created from sqlite_schema
  Wiki: must-read wiki/pages/cli/commands.md — a group registers through its own `use` line, variant and run arm in `cli.rs`; that `use` line is what conflicts with TSK-033 on merge
  Wiki: must-read wiki/pages/metamodel/fields-and-traits.md — field names are unique across traits and types, so one index per field name is enough; no character restriction exists yet (TSK-046)
  Wiki: read wiki/pages/development/reviewing.md, wiki/pages/storage/persisting/removal.md, wiki/pages/storage/query.md, wiki/pages/storage/indexes.md, wiki/pages/cli/setup/indexes.md
  Wiki: missing — how SQL text built from a validated name is escaped (identifier vs string literal, NUL bytes); proposed note in agents/reviewer/sql-field-name-probes.md
- 2026-10-13 Leader: merged into release/0.2 (cli.rs `use` conflict with TSK-033: both lines kept); checks pass.
