---
id: TSK-040
title: "Records related by service, item or scope"
status: completed
requirement: REQ-002
release: 0.2
branch: task/TSK-040-related-records
depends_on: [TSK-031, TSK-036]
scope: [crates/storage/src/related.rs, crates/storage/src/related/**, crates/storage/src/lib.rs, crates/storage/tests/related*.rs, crates/cli/src/commands/records/related.rs, crates/cli/src/commands/records/mod.rs, crates/cli/tests/records_related*.rs, wiki/pages/cli/find/list.md, wiki/pages/cli/find/README.md, wiki/pages/storage/query.md]
wiki:
  - wiki/pages/cli/errors.md   # the messages of an unknown record
  - wiki/pages/storage/README.md   # the schema and the columns the query reads
  - wiki/pages/cli/records.md   # a record is named by key or id; unknown names are refused
  - wiki/pages/metamodel/builtin-traits.md   # the built-in scope, one of the three things shared
  - wiki/pages/storage/builtin.md   # the scope column that the search reads
  - wiki/pages/metamodel/itil-pack.md   # service and configuration_item fields of the pack types
  - wiki/pages/cli/commands.md   # laying out a command in the records group
rounds: { review: 1/3, defect: 0/3 }
approved_by: owner (chat, 2026-10-13 — REQ-002 "approved")
---
## Must read

[worker, reviewer]
- wiki/pages/cli/find/list.md   # closest model: record list, output and JSON (the filters of TSK-036 are added there)
- wiki/pages/cli/links.md   # links a record starts and receives; a link marked as linked
- wiki/pages/storage/query.md   # closest model for the work: the query in storage that the related search extends
- wiki/pages/metamodel/relations.md   # relation kinds and what a link means

[tester]
- wiki/pages/cli/find/list.md   # what record list prints and its JSON
- wiki/pages/cli/links.md   # link add/list output, to set up linked records

## Goal
`itil record related <record>` lists open records that share its service, configuration item or scope, so the incident to link is found in one command (REQ-002 §2.7).

## Acceptance criteria
```gherkin
Scenario: Shared configuration item
  Given CHG-1 on pg-main-01 and open incidents INC-1, INC-2 on pg-main-01 and INC-3 on auth-01
  When `itil record related CHG-1` runs
  Then INC-1 and INC-2 are listed with what they share; INC-3 is not

Scenario: Only open, not already linked twice
  Then closed or cancelled records (by category) are left out, and records already linked are marked as linked

Scenario: JSON
  Then `--json` gives each record with the shared values
```

## Constraints
- The query runs in storage (TSK-031).
- Crate roots (`lib.rs`): only this task's own lines (ADR-012). Stored data refuses unknown keys and reads back
  what was written (ADR-011). Tests use temporary database files, never the default one.

## Out of scope
- Ranking or fuzzy matching.

## Testing notes
- Binary tests.

## Release notes
- `itil record related` finds records to link.

## Log
- 2026-10-13 Leader: created from REQ-002 (v0.2 plan).
- 2026-10-13 Leader: scope adds wiki/pages/storage/query.md (librarian @ 0019d95).
- 2026-10-13 Leader: scope changed before dispatch so it does not overlap TSK-038 (which extends the storage query
  with OR): the related search lives in its own storage module (`related.rs`, `related/**`) and lib.rs (own lines,
  ADR-012) instead of `query.rs`/`query/**`. Dispatched with TSK-038 after TSK-036 merged.
- 2026-10-13 Leader: worker submission @ 23f6335 (new page wiki/pages/cli/find/related.md; outside scope under
  ADR-012: wiki/pages/cli/records.md). Wiki lines (worker):
  Wiki: must-read wiki/pages/cli/find/list.md — record list prints `key  state  title` with the key column padded and JSON as an array of records; the related output uses the same row and record JSON
  Wiki: must-read wiki/pages/cli/links.md — links have a direction (outgoing and incoming), so "already linked" checks both directions
  Wiki: must-read wiki/pages/storage/query.md — fields are read with `json_extract` using a path written into the SQL through `indexes::field_value_sql` so an index matches, and every value from the caller is bound
  Wiki: must-read wiki/pages/metamodel/relations.md — a Link joins record ids, not keys, so the linked mark compares ids
  Wiki: also used wiki/pages/metamodel/itil-pack.md (service_context: service, configuration_item text; pack state categories, cancelled in every type), wiki/pages/storage/builtin.md (scope column), wiki/pages/cli/errors.md (`there is no record "X"`), wiki/pages/cli/records.md
  Wiki: created wiki/pages/cli/find/related.md
  Wiki: updated wiki/pages/cli/find/README.md, wiki/pages/cli/records.md (outside scope, ADR-012: command list and pointer)
- 2026-10-13 Leader: review round 1 — PASS. Non-blocking: (1) wiki/pages/cli/README.md:26 command index misses
  `related` → librarian batch; (2) new page find/related.md outside scope (list.md and query.md at the word limit) —
  accepted; (3) question: a stored scope still counts while the scope trait is off. Leader decision: stored built-in
  values count in searches whatever the mode (off stops setting and checking them, not reading them; same for
  `record list --scope`); the librarian documents it. Wiki lines (reviewer):
  Wiki: must-read wiki/pages/cli/find/list.md — record list prints `key  state  title` with a padded key column and JSON as an array of records; related reuses that row and embeds the same record JSON under `record`
  Wiki: must-read wiki/pages/cli/links.md — links have an outgoing and an incoming direction; checked that `linked_ids` reads both (`link_table::outgoing` targets plus `incoming` sources)
  Wiki: must-read wiki/pages/storage/query.md — fields are read through `indexes::field_value_sql` and every caller value is bound; checked in `selection()` and with a value containing `' OR 1=1 --`
  Wiki: must-read wiki/pages/metamodel/relations.md — a link joins record ids, not keys, so the linked mark compares `record.id`
  Wiki: read wiki/pages/development/reviewing.md, wiki/guidelines.md (600-word and 10-item limits), records/design/architecture-management/ADR-012-rules-from-m2.md, wiki/pages/metamodel/builtin-traits.md (no rule on off-mode values)
  Wiki: also used wiki/pages/cli/README.md (command index left incomplete), wiki/pages/storage/builtin.md
  Wiki: missing whether a record's stored built-in values (scope) count for searches while the trait is off
- 2026-10-13 Leader: merged into release/0.2 (8bd822c); `scripts/check.sh` all groups pass.
