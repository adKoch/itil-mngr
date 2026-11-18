---
covers: [crates/cli/src/commands/status/**, crates/cli/tests/status*.rs]
reviewed: 2026-11-18
---
# itil status

`itil status` prints the dashboard: each of its views with the records it finds now (REQ-002 §2.6, TSK-039).
A view runs as `record list --view` runs it (`views.md`): the same `saved_query`, with me, me's groups and the
time put in, so a view gives the same records in both.

## The dashboard
- `itil status set <view>...` picks the views and their order (only there, not `db set`; Leader, 2026-10-13):
  `the dashboard now shows urgent, mine`, JSON `{"dashboard": [keys]}`. A key that names no view or is given twice
  is refused, exit code 1, listing each problem; nothing changes. Kept in the settings table, so it is the
  database's, not a person's (`../setup/me.md`); no event.
- Until set: every view of the database, in the order added. A new pack database has the ten default views
  (`../packs/new-file.md`, `../../metamodel/itil-pack/README.md`), so its dashboard shows them in the pack's order.
- A view removed after it was set shows `refused: there is no view "x"` in its place.
- No views: `no views in the dashboard`, exit code 0.

## The default views
`crates/cli/pack/views/*.toml`, in this order; "open" is the categories new, active and waiting; each is limited
to 20 records.
- `mine`: open, assigned to me; by priority, then due. `group_queue` (My group's queue): open, of a group of me,
  assigned to nobody (the worker's reading of "queue").
- `urgent`: open, priority ≤ 2 or impact 1 (priority 1 is highest). `in_flight`: active, newest update first.
- `coming_up`: open changes and releases whose `planned_start` is within 7 days (not `due`; Leader, 2026-10-13).
- `stale`: open, not updated in 14 days (Leader, 2026-10-13). `overdue`: open, due before now.
- `recent`: updated in the last 24 hours. `known_errors`: open problems with `known_error` true.
- `reserved` (0.3, REQ-003 §2.6): reservations in category new or active whose `end` is after now and whose
  `start` is before now + 24 h, so the ones holding their resource now and the ones starting within a day; soonest
  start first. One that ended without being released drops out (it holds nothing). The human line is the
  `record list` one (`key  state  title`); `--json` gives each record with its `resource`, `holder`, `start` and
  `end` fields. A database made before 0.3 gets it with `pack import` (`../packs/README.md`).
No "watching" view: events record no actor in 0.2 (Leader, 2026-10-13).

## Output
Human: per view a heading `Name (key)`, then its records indented, in the line `record list` prints
(`key  state  title`, from `records::record_rows` in `records/output.rs`, so the two cannot drift), or
`no records`; views apart by a blank line.
`--json`: `{"views": [{"key", "name", "records": [record]}]}`, one object per view; a record as `record list`
gives it.

## Nothing to show is not a failure
- A view that compares with me (`me` or `my_groups`) while nobody is named is skipped:
  `skipped: it compares with me, who is not set`, and a last line `to see them, set ITIL_USER or run
  `itil db set me <user>`` (`failure.rs`'s `HOW_TO_SET_ME`, the text `db info` and `record list --view` give).
  JSON: `"skipped"` instead of `"records"`.
- A view refused when it runs (a type changed since it was added; over 100 conditions once me's many groups are put
  in, `../../storage/query/view-running.md`) shows `refused: <reason>`, JSON `"refused"`; the other views still show.
- Only a storage failure fails the command (exit code 1).

## Tests
`crates/cli/tests/status.rs`, `status_dashboard.rs` (`status set`) and `pack_reservations.rs` (`reserved`), on a
pack database made by `db init`
(`status_support.rs`), with `ITIL_USER` set per command. Storage: `crates/storage/tests/settings.rs`.
