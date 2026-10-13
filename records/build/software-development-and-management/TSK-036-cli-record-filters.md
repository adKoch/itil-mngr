---
id: TSK-036
title: "CLI: record list filters, sort and limit"
status: completed
requirement: REQ-002
release: 0.2
branch: task/TSK-036-cli-record-filters
depends_on: [TSK-031, TSK-033]
scope: [crates/acceptance/tests/cli_record_set_m3.rs, crates/cli/src/commands/records/**, crates/cli/tests/records*.rs, wiki/pages/cli/find/list.md, wiki/pages/cli/find/README.md]
wiki:
  - wiki/pages/cli/errors.md   # the messages of an unknown field, category or value
  - wiki/pages/metamodel/fields-and-traits.md   # field kinds, to say which comparisons a filter allows
  - wiki/pages/storage/persisting/records.md   # the storage query of TSK-031, once its page exists
  - wiki/pages/metamodel/itil-pack.md   # pack field names such as priority and configuration_item the tests use
  - wiki/pages/testing/acceptance.md   # the acceptance tests of 0.1 that run `record list`
rounds: { review: 1/3, defect: 0/3 }
approved_by: owner (chat, 2026-10-13 — REQ-002 "approved")
---
## Must read

[worker, reviewer]
- wiki/pages/cli/find/list.md   # closest model: `record list`, its output and JSON (split from records.md; the filters are added here)
- wiki/pages/cli/records.md   # how `--set` values are read by kind, shared by --where
- wiki/pages/cli/commands.md   # the Context, Report and Failure a command uses

[tester]
- wiki/pages/cli/find/list.md   # what `record list` prints and its JSON
- wiki/pages/cli/errors.md   # the refusals a bad filter gives

## Goal
`itil record list` filters, sorts and limits in the database, so people and scripts find records without `jq` (REQ-002 §2.2).

## Acceptance criteria
```gherkin
Scenario: Field filters
  When `itil record list --type incident --where configuration_item=pg-main-01 --where priority<=2` runs
  Then only the matching records are listed; `--json` gives the same

Scenario: Category, tag, built-ins, text
  When `--category active`, `--tag prod`, `--assignee adam`, `--unassigned`, `--scope checkout`,
    `--due-before <time>` and `--text checkout` are used, alone or together
  Then the listed records match all of them

Scenario: Sort and limit
  When `--sort priority --sort -updated --limit 5` is used
  Then at most 5 records, in that order

Scenario: Bad filters are refused
  When a filter names an unknown field, an unknown category, or a value of the wrong kind
  Then exit code 1 naming it
```

## Constraints
- The number of filters, tags and sort keys one command can give is bounded, so a huge query is refused naming the
  limit instead of failing in the database (TSK-031 review).
- The number of filters, tags and sort keys one command can give is bounded, so a huge query is refused naming the
  limit instead of failing in the database (TSK-031 review).
- No filtering in the CLI itself; the query goes to storage (TSK-031).
- Crate roots (`lib.rs`): only this task's own lines (ADR-012). Stored data refuses unknown keys and reads back
  what was written (ADR-011). Tests use temporary database files, never the default one.

## Out of scope
- Saved views (TSK-038).

## Testing notes
- Binary tests.

## Release notes
- `itil record list` gains --where, --category, --tag, --assignee, --scope, --due-before, --text, --sort, --limit.

## Log
- 2026-10-13 Leader: created from REQ-002 (v0.2 plan).
- 2026-10-13 Leader: constraint added from the TSK-031 review (bounded query size).
- 2026-10-13 Leader: constraint added from the TSK-031 review (bounded query size).
- 2026-10-13 Leader: dispatched (wave 4) after TSK-033.
- 2026-10-13 Leader: worker Exception @ 78f6e7a — the 0.1 default order of `record list` (catalog order of types)
  cannot come from one database query; an M3 acceptance test pins it. Asked the owner (options: key order from 0.2,
  or a catalog-order sort in storage). Wiki lines (worker):
  Wiki: must-read wiki/pages/cli/find/list.md — list prints `key  state  title` and JSON is an array of records; the filters were added here
  Wiki: must-read wiki/pages/cli/records.md — `--set` reads a value by its field's kind (`values.rs`); --where reuses `read_value`
  Wiki: must-read wiki/pages/cli/commands.md — input refused before storage is `Failure::rejected` (exit code 1)
  Wiki: also used wiki/pages/storage/query.md — `RecordQueryError::Refused` / `Storage`; records come in key order when no sort is given (the cause of this exception)
  Wiki: also used wiki/pages/development/reviewing.md, wiki/pages/metamodel/itil-pack.md (priority, configuration_item)
  Wiki: updated wiki/pages/cli/find/list.md, wiki/pages/cli/find/README.md, wiki/pages/cli/records.md, wiki/pages/cli/errors.md, wiki/pages/storage/persisting/records.md
- 2026-10-13 Leader: Exception decided as option 1, the recommended one (owner said "continue" without choosing; it
  is on the RC checklist to confirm): from 0.2 `record list` without --sort is in key order. Scope adds
  crates/acceptance/tests/cli_record_set_m3.rs for that one expectation only.
- 2026-10-13 Leader: worker submission @ 76ed63c (on 78f6e7a, 7738fb0, merge 0a8bcae of release/0.2; outside scope
  under ADR-012: wiki/pages/cli/errors.md, wiki/pages/storage/persisting/records.md). Wiki lines (worker):
  Wiki: must-read wiki/pages/cli/find/list.md — list prints `key  state  title` and JSON is an array of records; the filters were added here
  Wiki: must-read wiki/pages/cli/records.md — `--set` reads a value by its field's kind (`values.rs`); --where reuses `read_value`
  Wiki: must-read wiki/pages/cli/commands.md — input refused before storage is `Failure::rejected` (exit code 1)
  Wiki: also used wiki/pages/storage/query.md — `RecordQueryError::Refused`/`Storage`; key order when no sort is given
  Wiki: also used wiki/pages/development/reviewing.md, wiki/pages/metamodel/itil-pack.md (priority, configuration_item)
  Wiki: updated wiki/pages/cli/find/list.md, wiki/pages/cli/find/README.md, wiki/pages/cli/records.md, wiki/pages/cli/errors.md, wiki/pages/storage/persisting/records.md
- 2026-10-13 Leader: review round 1 — PASS. Non-blocking: (1) the assertion message at cli_record_set_m3.rs:164
  still says "types in catalog order" → tester at the milestone test; (2) `--trait` naming an unused trait lists
  nothing before a bad --where/--sort is refused (documented in find/list.md). Wiki lines (reviewer):
  Wiki: must-read wiki/pages/cli/find/list.md — list prints `key  state  title` and JSON is an array of records; I checked the new filter and refusal lines against the binary's output
  Wiki: must-read wiki/pages/cli/records.md — `--set` values are read by the field's kind in `values.rs`; `--where` reuses `read_value`, now `pub(super)`
  Wiki: must-read wiki/pages/cli/commands.md — input refused before storage is `Failure::rejected` with exit code 1; the bound refusals and `QueryError` follow this
  Wiki: read wiki/pages/development/reviewing.md (merge-tree and worktree check procedure, wc -l on touched files, grep for lines made untrue by dropping a storage call)
  Wiki: also used wiki/pages/storage/query.md (field names are unique, so one kind per name; default key order; `RecordQueryError` variants)
- 2026-10-13 Leader: merged into release/0.2 (50ab5a8); `scripts/check.sh` all groups pass.
