---
id: TSK-048
title: "CLI and pack import: one copy of the view failure mapping, the list row and the set-me hint"
status: completed
requirement: REQ-002
release: 0.2
branch: task/TSK-048-cli-shared-view-helpers
depends_on: [TSK-039, TSK-045]
scope: [crates/cli/src/failure.rs, crates/cli/src/failure/**, crates/cli/src/commands/views/**, crates/cli/src/commands/status/**, crates/cli/src/commands/packs/mod.rs, crates/cli/src/pack/new_database.rs, crates/cli/src/commands/records/output.rs, crates/cli/src/commands/records/mod.rs, crates/cli/src/commands/db/settings.rs, wiki/pages/cli/commands.md, wiki/pages/cli/find/status.md, crates/storage/src/pack_import.rs, crates/storage/src/pack_import/**, crates/storage/tests/import_views.rs, crates/cli/tests/packs_import.rs]
wiki:
  - wiki/pages/cli/setup/me.md   # the "how to set me" text and where me is read
  - wiki/pages/cli/errors.md   # the texts and exit codes that must stay as they are
  - wiki/pages/storage/views.md   # the views errors that are mapped
  - wiki/pages/development/rust.md   # lint and size rules for the moved code
rounds: { review: 1/3, defect: 0/3 }
approved_by: owner (chat, 2026-10-13 — REQ-002 "approved")
---
## Must read
[worker, reviewer, tester]
- wiki/pages/cli/find/status.md   # the dashboard whose rows and me hint are shared (closest model)
- wiki/pages/cli/find/views.md   # `itil view` and `record list --view`: the other users of the failure mapping
- wiki/pages/cli/find/list.md   # the list row format the dashboard must reuse
- wiki/pages/cli/commands.md   # where shared CLI helpers live (failure.rs); the task changes what it covers

## Goal
Each piece of CLI behaviour that TSK-039 and TSK-045 had to copy because of their scopes exists once, so the
dashboard rows cannot drift from `record list` and a view refusal reads the same in every command.

## Acceptance criteria
```gherkin
Scenario: One view failure mapping
  Given a views error from `itil view`, `itil status`, `itil pack import` or creating a pack database
  Then each command reports it with the same text and exit code as before, from one mapping

Scenario: Dashboard rows are list rows
  When `itil status` and `itil record list --view urgent` run on the same database
  Then the records of the urgent view print the same in both, from one row format

Scenario: One "how to set me" text
  When me is needed and not set, in `itil db`, `itil record list --view`, or `itil status`
  Then the same text is shown, written once

Scenario: Pack import refusals of a view
  When a pack file holds a view with a bad key
  Then the refusal names the key once; crates/storage/src/pack_import.rs is within the 200-line limit

Scenario: Nothing else changes
  Then every existing test passes unchanged
```

## Constraints
- Behaviour and output stay as they are (except the doubled view key); no existing test may change, new tests may be added.
- `cli.rs`/`commands.rs` are not touched. Tests use temporary database files, never the default one.

## Out of scope
- New commands or options; changes to the kernel; storage beyond `pack_import`.

## Testing notes
- The existing binary tests are the check; compare outputs of the commands above before and after.

## Release notes
- (internal) shared CLI helpers for views; no visible change.

## Log
- 2026-10-13 Leader: created from the TSK-039 review (finding 4) and the TSK-045 submission (a fourth copy of the
  ViewsError mapping): repeats caused by scope limits, removed after 0.2's last feature task.
- 2026-10-13 Leader: adds TSK-045 review findings 1 and 2 (split pack_import.rs; a bad view key printed twice); scope adds crates/storage/src/pack_import.rs and pack_import/**.
- 2026-10-13 Leader: references set by the librarian @ 9e685c8; waits for TSK-045 to merge.
- 2026-10-13 Leader: dispatched after TSK-045 merged (scope also adds the import view tests, for new tests only).
- 2026-10-13 Leader: worker submission @ 9870cde (outside scope under ADR-012: wiki/pages/cli/find/views.md,
  wiki/pages/cli/packs.md, wiki/pages/metamodel/writing-a-pack.md). Wiki lines (worker):
  Wiki: must-read wiki/pages/cli/find/status.md — dashboard rows are indented `key  state  title` lines as `record list` prints, and the skipped-view last line is "to see them, set ITIL_USER or run `itil db set me <user>`"
  Wiki: must-read wiki/pages/cli/find/views.md — the `record list --view` me refusal text `view "mine" compares with me, who is not set; set ITIL_USER ...` must stay, and the page said it repeats db/settings.rs's
  Wiki: must-read wiki/pages/cli/find/list.md — `record list` prints `key  state  title`, which is now the one row format both commands use
  Wiki: must-read wiki/pages/cli/commands.md — `Failure` converts storage errors with `?`, and new cases are added only for a new exit code, so ViewsError got a `From` impl, not a new case
  Wiki: read wiki/pages/cli/setup/me.md, wiki/pages/cli/errors.md, wiki/pages/cli/packs.md
  Wiki: updated wiki/pages/cli/commands.md (ViewsError conversion and HOW_TO_SET_ME in failure.rs), wiki/pages/cli/find/status.md (rows from records::record_rows, the shared hint), wiki/pages/cli/find/views.md (hint is failure.rs's HOW_TO_SET_ME), wiki/pages/cli/packs.md (key named once: `view "a b": the key cannot hold spaces`; covers), wiki/pages/metamodel/writing-a-pack.md (covers)
- 2026-10-13 Leader: review round 1 — PASS (checked also against release/0.2 with the milestone tests @ ead65e7).
  Nitpicks: `view_problem` ends with a catch-all arm; HOW_TO_SET_ME lives in failure.rs though `db info` uses it.
  Wiki lines (reviewer):
  Wiki: must-read wiki/pages/cli/find/status.md — the dashboard prints each view's records indented, in the `key  state  title` line `record list` prints, and the skipped-view last line is "to see them, set ITIL_USER or run `itil db set me <user>`"
  Wiki: must-read wiki/pages/cli/find/views.md — the `record list --view` refusal for me is `view "mine" compares with me, who is not set; set ITIL_USER or run ...`, exit code 1, and the page said the text repeats db/settings.rs's (now corrected)
  Wiki: must-read wiki/pages/cli/find/list.md — `record list` prints `key  state  title` with keys padded to the longest, the row format the dashboard must reuse
  Wiki: must-read wiki/pages/cli/commands.md — storage errors are returned with `?` and `Failure` converts them; a new `Failure` case only for a new exit code
  Wiki: read wiki/pages/development/reviewing.md, wiki/pages/cli/setup/me.md, wiki/pages/cli/packs.md
  Wiki: also used agents/reviewer/pack-import-views-probes.md (TSK-045's probe showing the doubled key; I added the TSK-048 result to it)
- 2026-10-13 Leader: merged into release/0.2 (ad9973d); `scripts/check.sh` all groups pass.
