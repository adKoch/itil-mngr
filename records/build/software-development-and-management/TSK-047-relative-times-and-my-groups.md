---
id: TSK-047
title: "Query: times relative to now and the groups of me"
status: completed
requirement: REQ-002
release: 0.2
branch: task/TSK-047-relative-times-and-my-groups
depends_on: [TSK-038]
scope: [crates/kernel/src/query.rs, crates/kernel/src/query/**, crates/kernel/src/lib.rs, crates/kernel/src/views.rs, crates/kernel/src/views/tests.rs, crates/cli/src/commands/views/running.rs, crates/cli/src/commands/records/list.rs, crates/cli/src/commands/records/list/**, crates/cli/tests/views*.rs, wiki/pages/storage/query.md, wiki/pages/storage/query/**, wiki/pages/storage/README.md, wiki/pages/storage/views.md, wiki/pages/cli/find/views.md]
wiki:
  - wiki/pages/cli/find/views.md   # view files and `record list --view`, which run the new tests
  - wiki/pages/cli/find/list.md   # what `record list` prints, and the JSON the tester reads
  - wiki/pages/cli/setup/me.md   # how me is set and refused when unset; its groups come the same way
  - wiki/pages/architecture/README.md   # the kernel gets the time and the groups from the caller (ADR-008)
rounds: { review: 1/3, defect: 0/3 }
approved_by: owner (chat, 2026-10-13 — REQ-002 "approved")
---
## Must read
[worker, reviewer]
- wiki/pages/storage/views.md   # closest model: `me` is resolved when the view runs (`resolve_me`), checked on add with a stand-in
- wiki/pages/storage/query.md   # the query this task extends; it has no time relative to now and no groups-of-me test yet (at 599 words: split or move text to views.md)
- wiki/pages/metamodel/development.md   # ADR-011: a view stored before reads back and runs as before
[tester]
- wiki/pages/cli/find/views.md   # view files and `record list --view`
- wiki/pages/cli/find/list.md   # what `record list` prints and its JSON

## Goal
A saved view can compare with a time relative to when it runs and with the groups the person running it belongs
to, so the default views overdue, recent, coming up, stale and my group's queue can be stored (REQ-002 §2.6).

## Acceptance criteria
```gherkin
Scenario: A time relative to now
  Given a view "recent" that keeps records updated within the last 24 hours
  When `itil record list --view recent` runs on two different days
  Then each run lists the records updated in the 24 hours before that run

Scenario: Overdue and coming up
  Given a view comparing due with now, and one keeping changes whose planned start is between now and 7 days on
  Then each lists the records that match at the time it runs

Scenario: The groups of me
  Given me is adam, a member of the groups dba and ops
  When a view keeps records whose assignment group is one of me's groups
  Then it lists the records of dba and ops and no others; with me unset it is refused saying how to set it

Scenario: Checked on add
  When a view holds a relative time that cannot be read, or a groups-of-me test on a field it does not suit
  Then the view is refused when it is added, naming it
```

## Constraints
- The kernel stays free of IO and of the clock: the time and me's groups are given to it by the caller (ADR-008).
- A view stored before this task reads back and runs as before (ADR-011).
- The query bounds of TSK-038 still hold. `lib.rs`: only this task's own lines (ADR-012). Tests use temporary
  database files, never the default one.

## Out of scope
- The default views themselves and `itil status` (TSK-039).

## Testing notes
- Kernel and binary tests; the time a test runs at is given, not read from the clock.

## Release notes
- Views can say "within the last 24 hours", "before now" and "my groups".

## Log
- 2026-10-13 Leader: created from the TSK-039 Exception (option 1, Leader decision within REQ-002 §2.6): the five
  default views need times relative to now and the groups of me, which the query of TSK-038 cannot express.
- 2026-10-13 Leader: references set by the librarian @ 1d23884 (flag: storage/query.md at 599 words). Scope adds
  wiki/pages/storage/query/** and wiki/pages/storage/README.md so the page can become a folder. Dispatched.
- 2026-10-13 Leader: worker Exception (no code written): the check on add lives in `crates/kernel/src/views.rs`
  (`check_query`), outside scope. Decision: option 1, the recommended one: scope adds crates/kernel/src/views.rs
  and crates/kernel/src/views/tests.rs. Wiki lines (worker):
  Wiki: must-read wiki/pages/storage/views.md — Views::add checks the query by resolving me with the stand-in "me" and then planning it, so check-on-add is in views.rs
  Wiki: must-read wiki/pages/storage/query.md — `plan` refuses a `me` left in the query; storage answers only a `QueryPlan`, so new forms have to be filled in before planning
  Wiki: must-read wiki/pages/metamodel/development.md — ADR-011: a rule checked on read must also be checked on write; `add_stored` does not plan, so a view stored before reads back unchanged
  Wiki: read crates (no further pages); missing: none yet
- 2026-10-13 Leader: worker submission @ 8c44fcc (on release/0.2 @ d7aa960). Wiki lines (worker):
  Wiki: must-read wiki/pages/storage/views.md — Views::add checks a view by filling in me with a stand-in before planning; I extended it to fill in stand-ins for groups and now too
  Wiki: must-read wiki/pages/storage/query.md — plan refuses a `me` that was not filled in; storage answers only a planned query, so relative times and my_groups are filled in before plan
  Wiki: must-read wiki/pages/metamodel/development.md — ADR-011: add_stored does not plan, so views stored before TSK-047 still read back; the new checks run only in Views::add
  Wiki: also used wiki/pages/cli/find/views.md — view files in TOML, the refusal text for an unset me
  Wiki: also used wiki/guidelines.md — 600-word limit, 120-character lines; open tasks' wiki paths are checked (why query.md was not moved)
  Wiki: updated wiki/pages/storage/views.md — new section "Running a view": Running/resolve, me, my_groups, relative times, stand-ins on add, limit 0 for me in no group; Me section folded into it
  Wiki: updated wiki/pages/storage/query.md — the tests `my_groups` and `{"now": …}`, and what plan refuses if not filled in
  Wiki: updated wiki/pages/storage/README.md — the views.md row
  Wiki: updated wiki/pages/cli/find/views.md — TOML examples (recent, overdue, coming up, my groups), what running.rs gives the kernel, views_relative.rs and its clock
  Wiki: missing — fixed: "a query has no time relative to now" / "cannot test groups of me" (TSK-039 worker) is now in storage/views.md
- 2026-10-13 Leader: review round 1 — PASS. Non-blocking: (1) bounds are checked after resolving, so a view with
  `my_groups` can pass on add and be refused at run time when me is in many groups → passed to TSK-039;
  (2) binary tests read the real clock (`context.rs` out of scope); margins of an hour or more, kernel tests give
  the time. Leader: no clock task for now. Wiki lines (reviewer):
  Wiki: must-read wiki/pages/storage/views.md — Views::add checks a view by resolving it with stand-ins and then planning it; storage answers only a planned query. I used this to check that the stand-ins (me, group, Unix epoch) give a kinds-only check and that `add_stored` still does not plan.
  Wiki: must-read wiki/pages/storage/query.md — `Query::plan` checks the bounds (`bounds.rs`, at most 100 conditions with each any_of alternative counted). That is how I found that bounds are checked after `my_groups` spreads (finding 1).
  Wiki: must-read wiki/pages/metamodel/development.md — ADR-011: a view stored before reads back and runs as before. I checked that `resolve` returns a query without me, my_groups or relative times unchanged, and that the serde shapes only gain the `my_groups` word.
  Wiki: read wiki/pages/development/reviewing.md, wiki/pages/cli/find/views.md
  Wiki: missing — that bounds are checked after a query is resolved, so a view can pass on add and be refused at run time (I wrote it in agents/reviewer/view-resolve-probes.md for the librarian)
- 2026-10-13 Leader: merged into release/0.2 (2ddb55c); `scripts/check.sh` all groups pass.
