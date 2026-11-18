---
id: TSK-039
title: "itil status and the default views"
status: completed
requirement: REQ-002
release: 0.2
branch: task/TSK-039-status-and-default-views
depends_on: [TSK-038, TSK-035, TSK-047]
scope: [crates/storage/src/pack_loading.rs, crates/storage/src/settings.rs, crates/storage/tests/settings.rs, crates/cli/src/commands/db/settings.rs, crates/cli/tests/views.rs, crates/cli/tests/views_relative.rs, crates/storage/tests/pack_loading*.rs, crates/cli/src/cli.rs, crates/cli/src/commands.rs, crates/cli/src/commands/status/**, crates/cli/pack/views/**, crates/cli/src/pack.rs, crates/cli/src/pack/**, crates/cli/tests/status*.rs, crates/cli/tests/pack.rs, wiki/pages/cli/find/status.md, wiki/pages/cli/find/README.md, wiki/pages/cli/pack.md, wiki/pages/metamodel/itil-pack.md]
wiki:
  - wiki/pages/cli/find/README.md   # where the status page sits
  - wiki/pages/cli/errors.md   # how a refusal and a note are printed
  - wiki/pages/metamodel/writing-a-pack.md   # the TOML form of a view file
  - wiki/pages/testing/acceptance.md   # the 0.1 acceptance tests that a changed pack may break
  - wiki/pages/cli/README.md   # `db info` and me
  - wiki/pages/storage/query.md   # the query each default view is written in
  - wiki/pages/metamodel/builtin-traits.md   # assignee, group and due, which "mine", "my group's queue" and "overdue" use
  - wiki/pages/cli/setup/builtin.md   # the modes: with a built-in off its views have nothing to test
rounds: { review: 2/3, defect: 0/3 }
approved_by: owner (chat, 2026-10-13 — REQ-002 "approved")
---
## Must read
[worker, reviewer]
- wiki/pages/cli/traits.md   # a library managed from files, which views copy (TSK-038 adds cli/find/views.md)
- wiki/pages/cli/pack.md   # how the pack's files are compiled in and loaded into a new database
- wiki/pages/metamodel/itil-pack.md   # the pack types, states and categories the default views name
- wiki/pages/cli/find/list.md   # the list output and JSON that each dashboard view repeats
[tester]
- wiki/pages/cli/find/list.md   # what a list prints and its JSON
- wiki/pages/cli/pack.md   # what `db init` creates

## Goal
`itil status` shows each person a configurable dashboard — their work, urgent and ongoing records — and new pack databases ship useful default views (REQ-002 §2.6).

## Acceptance criteria
```gherkin
Scenario: The dashboard
  Given a pack database with records assigned to adam, urgent incidents and changes being implemented
  When adam runs `itil status`
  Then it prints each view of the dashboard with its records; `--json` gives one object per view

Scenario: Default views
  Then a new pack database has the views mine, my group's queue, urgent, in flight, coming up, stale, overdue,
    recent and known errors, and the dashboard lists them

Scenario: Configurable
  When the dashboard is set to mine and urgent
  Then `itil status` shows only those; the setting is kept

Scenario: Empty and unknown
  When a view in the dashboard has no records, or me is not set
  Then it says so instead of failing; views that need me are skipped with a note
```

## Constraints
- "Urgent" = priority <= 2 or impact 1, open by category (owner: priority 1 is highest). `cli.rs`/`commands.rs`:
  only this group's lines.
- Crate roots (`lib.rs`): only this task's own lines (ADR-012). Stored data refuses unknown keys and reads back
  what was written (ADR-011). Tests use temporary database files, never the default one.

## Out of scope
- Views in pack export and import (TSK-045); notifications, a feed.

## Testing notes
- Binary tests on pack databases.

## Release notes
- `itil status` shows your work and what is urgent or in flight.

## Log
- 2026-10-13 Leader: created from REQ-002 (v0.2 plan).
- 2026-10-13 Leader: changed after the librarian's references batch @ 095c2c4 (scope, dependencies or criteria).
- 2026-10-13 Leader: dispatched (wave 6) after TSK-038 merged.
- 2026-10-13 Leader: worker Exception (nothing committed): overdue, recent, coming up, stale and my group's queue
  cannot be stored views — the query has no time relative to now and no "groups of me". Decision: option 1, the
  recommended one, within REQ-002 §2.6: new task TSK-047 widens the query first; TSK-039 waits for it and then goes
  ahead as written. Details decided (on the RC checklist): stale = open and not updated in 14 days; coming up = a
  planned window starting within 7 days (REQ-002 wording "window in 7 days"), not `due`. Wiki lines (worker):
  Wiki: must-read wiki/pages/cli/traits.md — views copy its file form: unknown keys refused, read whole (ADR-011)
  Wiki: must-read wiki/pages/cli/pack.md — the pack's files are embedded with include_str! and loaded in one transaction into the draft file
  Wiki: must-read wiki/pages/metamodel/itil-pack.md — only change and release have planned_window (planned_start); problem has known_error; resolved/fulfilled/deployed are done
  Wiki: must-read wiki/pages/cli/find/list.md — a view runs as stored via `record list --view`; `me` comes from context.me
  Wiki: read wiki/pages/cli/find/views.md, wiki/pages/storage/views.md, wiki/pages/storage/query.md, wiki/pages/metamodel/builtin-traits.md, wiki/pages/cli/setup/builtin.md, wiki/pages/cli/errors.md, wiki/pages/cli/find/README.md
  Wiki: missing — no page says that a query has no time relative to now, or that it cannot test "groups of me"
- 2026-10-13 Leader: TSK-047 merged (2ddb55c); work resumes.
- 2026-10-13 Leader: worker Exception @ 85fa981 (scenarios 1, 2, 4 built): the dashboard setting cannot be stored
  within scope, and the default views in pack databases break 10 views tests. Decision: option 1, the recommended
  one: scope adds crates/storage/src/settings.rs, crates/storage/tests/settings.rs, crates/cli/src/commands/db/settings.rs
  (its match lines only), crates/cli/tests/views.rs and crates/cli/tests/views_relative.rs (non-colliding test view
  keys and the list assertions; what each test checks stays). The dashboard is set with `itil status set <view>...`
  only. On the RC checklist: "my group's queue" = open, of a group of me, assigned to nobody. Wiki lines (worker):
  Wiki: must-read wiki/pages/cli/traits.md — views copy the library's file form; unknown keys are refused (ADR-011), so the pack's view files parse straight into `kernel::View`
  Wiki: must-read wiki/pages/cli/pack.md — the pack is compiled in with include_str! and built in a draft file published whole, so the default views go into the draft too
  Wiki: must-read wiki/pages/metamodel/itil-pack.md — only change and release have planned_window (planned_start), problem has known_error, and resolved/fulfilled/deployed are done, so "open" is new, active and waiting
  Wiki: must-read wiki/pages/cli/find/list.md — each dashboard view repeats the `key  state  title` line and the record JSON of `record list`
  Wiki: also used wiki/pages/cli/find/views.md, wiki/pages/storage/views.md (relative times, my_groups, bounds after resolving), wiki/pages/storage/query.md, wiki/pages/cli/setup/builtin.md, wiki/pages/testing/acceptance.md
  Wiki: created wiki/pages/cli/find/status.md
  Wiki: updated wiki/pages/cli/find/README.md, wiki/pages/cli/pack.md, wiki/pages/metamodel/itil-pack.md (default views moved to status.md to keep the page under 600 words)
  Wiki: missing — no page says that the `settings` table is read whole into a struct that refuses unknown names, so a new setting needs storage's `Settings`
- 2026-10-13 Leader: worker submission @ 08cd834 (on 85fa981; cut from d0f0ccf; outside scope under ADR-012:
  wiki/pages/cli/setup/me.md, wiki/pages/cli/find/views.md; worker note agents/worker/TSK-039-status.md).
  Wiki lines (worker):
  Wiki: must-read wiki/pages/cli/traits.md — views copy the library's file form; unknown keys are refused (ADR-011), so the pack's view files parse straight into `kernel::View`
  Wiki: must-read wiki/pages/cli/pack.md — the pack is compiled in with include_str! and built in a draft file published whole, so the default views go into the draft too
  Wiki: must-read wiki/pages/metamodel/itil-pack.md — only change and release have planned_window (planned_start), problem has known_error, and resolved/fulfilled/deployed are done, so "open" is new, active and waiting
  Wiki: must-read wiki/pages/cli/find/list.md — each dashboard view repeats the `key  state  title` line and the record JSON of `record list`
  Wiki: also used wiki/pages/cli/find/views.md, wiki/pages/storage/views.md (relative times, my_groups, bounds after resolving), wiki/pages/storage/query.md, wiki/pages/cli/setup/builtin.md, wiki/pages/testing/acceptance.md
  Wiki: created wiki/pages/cli/find/status.md
  Wiki: updated wiki/pages/cli/find/README.md, wiki/pages/cli/pack.md, wiki/pages/metamodel/itil-pack.md (default views described in status.md to keep the page under 600 words)
  Wiki: updated wiki/pages/cli/setup/me.md (outside scope, ADR-012: `Settings` now also holds the dashboard, which is not a `Setting`)
  Wiki: updated wiki/pages/cli/find/views.md (outside scope, ADR-012: its test database now holds the default views, so test views take other keys)
  Wiki: missing — no page said that the `settings` table is read whole into a struct that refuses unknown names; me.md now says it next to the dashboard
- 2026-10-13 Leader: review round 1 — CHANGES REQUESTED: (blocking) crates/cli/tests/pack.rs at 202 lines with no
  exception comment; (blocking) wiki/pages/cli/README.md made untrue (status, db init's default views). Non-blocking:
  default view keys written out in several places; three repeats caused by scope limits (ViewsError mapping,
  `record list` row format, "how to set me" text) → cleanup task candidate after 0.2's last task. Wiki lines (reviewer):
  Wiki: must-read wiki/pages/cli/traits.md — a library managed from files whose file form is the stored form and refuses unknown keys; checked that the pack's view files are added with `itil view add` in tests/pack.rs
  Wiki: must-read wiki/pages/cli/pack.md — the pack is compiled in and built in a draft file published whole; checked that the default views are added inside `fill` on the draft, so they appear with the file or not at all
  Wiki: must-read wiki/pages/metamodel/itil-pack.md — only change and release have planned_start, problem has known_error; checked that coming_up and known_errors name only those types and that "open" = new, active, waiting
  Wiki: must-read wiki/pages/cli/find/list.md — the `key  state  title` line and record JSON of `record list`; compared the dashboard rows with `record list --view urgent` by hand
  Wiki: read wiki/pages/development/reviewing.md, wiki/pages/storage/views.md, wiki/pages/cli/README.md, wiki/pages/cli/setup/builtin.md, wiki/pages/cli/find/status.md, wiki/pages/cli/setup/me.md, wiki/pages/cli/find/views.md
  Wiki: also used .claude/rules/clean-code.md (rules 11, 17)
- 2026-10-13 Leader: worker resubmission @ 6b7446a (on 08cd834; findings 1–3 fixed). Wiki lines (worker):
  Wiki: must-read wiki/pages/cli/traits.md — views copy the library's file form; unknown keys are refused (ADR-011), so the pack's view files parse straight into `kernel::View`
  Wiki: must-read wiki/pages/cli/pack.md — the pack is compiled in and built in a draft file published whole; `tests/pack.rs` adds each pack file with the add command, which now covers every file in `pack/views/`
  Wiki: must-read wiki/pages/metamodel/itil-pack.md — the pack types, states and categories the views name; "open" is new, active and waiting
  Wiki: must-read wiki/pages/cli/find/list.md — each dashboard view repeats the `key  state  title` line and the record JSON of `record list`
  Wiki: also used wiki/pages/development/reviewing.md ("What the checks miss": the 200-line soft limit is not linted)
  Wiki: updated wiki/pages/cli/README.md (outside scope, ADR-012: `db init` brings the default views, `itil status [set <view>...]` added to Commands, `find/` covers status)
- 2026-10-13 Leader: review round 2 — PASS (findings 1–3 fixed). Wiki lines (reviewer):
  Wiki: must-read wiki/pages/cli/traits.md — the library's file form is the stored form and refuses unknown keys; the form test now runs `itil view add` on every pack view file
  Wiki: must-read wiki/pages/cli/pack.md — `tests/pack.rs` adds each pack file with its add command; checked this line is still true after the test reads `pack/views/`
  Wiki: must-read wiki/pages/metamodel/itil-pack.md — the pack types and categories the views name; nothing in this round changes the views
  Wiki: must-read wiki/pages/cli/find/list.md — the `record list` line and JSON the dashboard repeats; nothing in this round changes them
  Wiki: read wiki/pages/cli/README.md, wiki/pages/development/reviewing.md
  Wiki: also used .claude/rules/clean-code.md (rules 11, 17)
- 2026-10-13 Leader: merged into release/0.2 (b27a4e0); `scripts/check.sh` all groups pass.
