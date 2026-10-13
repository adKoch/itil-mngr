---
id: TSK-038
title: "Saved views"
status: completed
requirement: REQ-002
release: 0.2
branch: task/TSK-038-views
depends_on: [TSK-036, TSK-044]
scope: [crates/kernel/src/query.rs, crates/kernel/src/query/**, crates/storage/src/query.rs, crates/storage/src/query/**, crates/kernel/src/views.rs, crates/kernel/src/views/**, crates/kernel/src/lib.rs, crates/storage/src/views.rs, crates/storage/src/views/**, crates/storage/src/lib.rs, crates/storage/tests/views*.rs, crates/cli/src/cli.rs, crates/cli/src/commands.rs, crates/cli/src/commands/views/**, crates/cli/src/commands/records/list.rs, crates/cli/src/commands/records/list/**, crates/cli/tests/views*.rs, wiki/pages/cli/find/views.md, wiki/pages/cli/find/README.md, wiki/pages/storage/README.md, wiki/pages/metamodel/views.md, wiki/pages/metamodel/README.md, wiki/pages/storage/query.md]
wiki:
  - wiki/pages/storage/persisting/README.md   # one immediate transaction per change, with its schema event
  - wiki/pages/storage/builtin.md   # the `views` table that migration 0005 made, and the built-in columns a view may test
  - wiki/pages/metamodel/builtin-traits.md   # assignee, scope and due, which a view filters on
  - wiki/pages/cli/errors.md   # the messages of an unknown field, category or key
  - wiki/pages/metamodel/fields-and-traits.md   # field kinds, to check a view's comparisons
  - wiki/pages/metamodel/writing-a-pack.md   # the TOML form and its refusals, the model for a view file
  - wiki/pages/cli/README.md   # `db info` and me, from TSK-044
rounds: { review: 2/3, defect: 0/3 }
approved_by: owner (chat, 2026-10-13 — REQ-002 "approved")
---
## Must read
[worker, reviewer]
- wiki/pages/cli/traits.md   # closest model: a library managed from files (`add <file>`, list, show, remove) and its output
- wiki/pages/cli/find/list.md   # `record list`, which gains `--view` and the filters of TSK-036
- wiki/pages/storage/query.md   # the query a view holds, which this task extends with OR
- wiki/pages/metamodel/development.md   # ADR-011: view files refuse unknown keys; stored views read back what was written
[tester]
- wiki/pages/cli/find/list.md   # what `record list` prints and its JSON
- wiki/pages/cli/traits.md   # output and exit codes of a managed library

## Goal
A view is a saved query kept in the database and managed like traits, so `itil record list --view urgent` runs the same query for everyone (REQ-002 §2.6).

## Acceptance criteria
```gherkin
Scenario: A view is added and run
  Given a view file "urgent" (category active or new, priority <= 2, sort priority, limit 20)
  When `itil view add urgent.toml` and `itil record list --view urgent` run
  Then the records match the view; `itil view list|show` show it

Scenario: Me in a view
  Given me is adam
  When a view filters on assignee = me
  Then it lists adam's records; without me set it is refused saying how to set it

Scenario: Checked and kept
  When a view names an unknown field or category, or has an unknown key
  Then it is refused naming it; views are logged and read back after reopening

Scenario: Removed
  When `itil view remove urgent` runs
  Then it is gone
```

## Constraints
- A view can combine conditions with OR (e.g. "urgent": priority <= 2 or impact = 1); TSK-031's query has only AND,
  so this task extends the query (Leader decision, 2026-10-13).
- View files are TOML (JSON by extension). `cli.rs`/`commands.rs`: only this group's lines (ADR-012).
- Crate roots (`lib.rs`): only this task's own lines (ADR-012). Stored data refuses unknown keys and reads back
  what was written (ADR-011). Tests use temporary database files, never the default one.

## Out of scope
- The dashboard and default views (TSK-039); views in packs (TSK-045).

## Testing notes
- Kernel, storage and binary tests.

## Release notes
- Saved views: `itil view` and `record list --view`.

## Log
- 2026-10-13 Leader: created from REQ-002 (v0.2 plan).
- 2026-10-13 Leader: scope adds the kernel and storage query modules; OR between conditions added to Constraints (gap found in TSK-031).
- 2026-10-13 Leader: scope adds wiki/pages/storage/query.md (librarian @ 0019d95).
- 2026-10-13 Leader: dispatched (wave 5) after TSK-036 merged; concurrent with TSK-040 (scopes do not overlap).
- 2026-10-13 Leader: worker submission @ d325c4f (on d991804; new pages wiki/pages/cli/find/views.md,
  wiki/pages/storage/views.md; outside scope under ADR-012: wiki/pages/cli/README.md, wiki/pages/cli/find/list.md).
  Merge with release/0.2 (TSK-040) conflicts only in the shared text wiki/pages/cli/find/README.md (Leader resolves).
  Wiki lines (worker):
  Wiki: must-read wiki/pages/cli/traits.md — trait files are TOML or JSON by extension, unknown keys are refused, and an unreadable file is one `cannot read <file>: …` line with exit code 1; view files work the same way
  Wiki: must-read wiki/pages/cli/find/list.md — `record list` builds one `kernel::Query` and prints what `query_records` returns, filtering nothing itself; `--view` follows that and only swaps where the query comes from
  Wiki: must-read wiki/pages/storage/query.md — every condition and every tag must hold (AND only), and storage binds every value from the query; `any_of` adds OR groups the same way with bound parameters
  Wiki: must-read wiki/pages/metamodel/development.md — a rule checked on read must also be checked on write, and a rule added later is left out of the read path (`add_stored`); views check their query only on add
  Wiki: also used wiki/pages/storage/builtin.md (the `views` table from migration 0005, rows like `scopes`), wiki/pages/cli/README.md and wiki/pages/cli/commands.md (`context.me`, the group layout), wiki/pages/storage/persisting/README.md (one immediate transaction plus its schema event)
  Wiki: created wiki/pages/cli/find/views.md, wiki/pages/storage/views.md (covers the kernel and storage sides like query.md; it is in storage/ because metamodel/ already has 10 items)
  Wiki: updated wiki/pages/storage/query.md (`any_of`, `me`, the new refusals; tightened to stay at 600 words), wiki/pages/storage/README.md (view events, item line), wiki/pages/cli/find/README.md (item line)
  Wiki: updated outside scope (ADR-012) wiki/pages/cli/README.md (the `itil view` command line), wiki/pages/cli/find/list.md (the `--view` line); both no longer listed every command or option
  Wiki: missing wiki/pages/cli/errors.md has no lines for the view refusals (outside scope, not changed). storage/query.md and storage/README.md are now exactly at the 600-word limit, so TSK-040's edits to query.md will need to split it into a folder.
- 2026-10-13 Leader: review round 1 — CHANGES REQUESTED: (blocking) a view's query has no bound on conditions or
  any_of alternatives; a 1,100-alternative view is accepted and then fails on every run with a database error.
  Non-blocking: wiki pages still call views future work; a 160-character doc line; errors.md lacks view refusals
  (→ librarian). Leader note to the worker: ADR-012 rule 3 (no size bound on owner files) stands; the finding
  applies to the count of query parts. Wiki lines (reviewer):
  Wiki: must-read wiki/pages/cli/traits.md — a managed library takes `add <file>` in TOML or JSON by extension and refuses an unreadable file as one `cannot read <file>: …` line with exit code 1; I checked view files against that (x2–x5 probes)
  Wiki: must-read wiki/pages/cli/find/list.md — `record list` limits `--where`, `--category` and `--tag` to 50 before the database is opened; the view path to the same query has no such limit (finding 1)
  Wiki: must-read wiki/pages/storage/query.md — every value from the query is a bound parameter except field paths; checked that `Expression::any_of` binds the group's parameters
  Wiki: must-read wiki/pages/metamodel/development.md — a rule added later goes in the add path and is left out of `add_stored`; checked that `Views::add_stored` checks names only
  Wiki: read wiki/pages/development/reviewing.md (merge-tree/worktree procedure, TOML probe, wc -l on touched files), wiki/guidelines.md (120-character wrap)
  Wiki: also used wiki/pages/cli/README.md, wiki/pages/storage/README.md, wiki/pages/cli/find/views.md, wiki/pages/storage/views.md
  Wiki: missing wiki/pages/cli/errors.md — the view refusals (outside this task's scope)
- 2026-10-13 Leader: worker resubmission @ 8759a62 (on merge 8777250 of release/0.2 @ 7d0d6bf; kernel-wide query
  bounds in `Query::plan`: 100 conditions incl. any_of alternatives, 100 per list, 10 sort keys, 1,000 title
  characters). Wiki lines (worker):
  Wiki: must-read wiki/pages/cli/find/list.md — `record list` limits `--where`, `--category` and `--tag` to 50 each, `--sort` to 10 and `--text` to 1,000 characters before the database is opened; the kernel's bounds for every query sit at or above these
  Wiki: must-read wiki/pages/metamodel/development.md — a rule checked on write but left out of reading back; the bounds run in `plan` (on add and on every run), not in `Views::add_stored`, so stored views still load
  Wiki: must-read wiki/pages/storage/query.md — `Query::plan` is where the kernel refuses a query and names the part; the bound refusal joins that list
  Wiki: must-read wiki/pages/cli/traits.md — refusals of a managed library's input are exit code 1 with one `error:` line, as the oversized view now is
  Wiki: updated wiki/pages/storage/views.md (Bounds section), wiki/pages/storage/query.md (refusal list), wiki/pages/cli/find/views.md (oversized view refused on add), wiki/pages/cli/find/README.md (merge, plus views no longer described as future work), wiki/pages/cli/README.md (same wording fix, outside scope, ADR-012)
  Wiki: missing wiki/pages/cli/errors.md has no lines for the view refusals (outside scope, follow-up for the librarian)
- 2026-10-13 Leader: review round 2 — PASS (findings 1–3 fixed; 4, errors.md lacks view refusals → librarian).
  Wiki lines (reviewer):
  Wiki: must-read wiki/pages/cli/traits.md — a refusal of a managed library's input is one `error:` line with exit code 1; the oversized view is refused that way
  Wiki: must-read wiki/pages/cli/find/list.md — `record list` limits `--where`, `--category` and `--tag` to 50 each, `--sort` to 10 and `--text` to 1,000; the kernel's bounds sit at or above these, so the CLI does not change
  Wiki: must-read wiki/pages/storage/query.md — `Query::plan` is where a query is refused, naming the part; the bound refusal is added there
  Wiki: must-read wiki/pages/metamodel/development.md — `add_stored` leaves out rules added later; the bounds run in `plan`, so stored views still load
  Wiki: read wiki/pages/development/reviewing.md (merge-tree and worktree procedure)
  Wiki: also used wiki/pages/storage/views.md, wiki/pages/cli/find/views.md, wiki/pages/cli/find/README.md
  Wiki: missing wiki/pages/cli/errors.md — the view refusals (outside this task's scope)
- 2026-10-13 Leader: merged into release/0.2 (d4a73ad); `scripts/check.sh` all groups pass.
