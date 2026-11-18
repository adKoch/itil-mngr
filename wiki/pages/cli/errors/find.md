---
covers: [crates/cli/src/commands/views/**, crates/cli/src/commands/status/**, crates/kernel/src/views/error.rs, crates/storage/src/pack_import/import.rs]
reviewed: 2026-11-18
---
# Refusals of the find commands

Split from `README.md` (the refusals of the other commands). All exit code 1, one `error:` line per problem; the
filters of `record list` are in `../find/list.md`, `record related` in `../find/related.md`.

## itil view
- `view add`, a file that cannot be read or parsed: `cannot read <file>: <reason> (line N)` (an unknown key is
  `unknown field ...`).
- `view add`, the view: `view "x" already exists`, `a view key cannot be blank`, `view key "x y" cannot hold spaces`,
  `view "x" needs a name`.
- `view add`, the query, naming the view: `view "odd": no type queried has a field "colour"`, or a part over its
  bound: `view "big": a query holds at most 100 conditions` (`../../storage/query/view-running.md`).
- `view add`, a column: `view "odd", column: no type queried has a field "colour"`, or more than ten: `view "odd" shows
  at most 10 columns` (`../../storage/query/views.md`).
- `view show|remove`, `record list --view`, an unknown key: `there is no view "x"`.

## record list --view
- `--view` with a filter, sort or limit option is a usage error (exit code 2).
- A view testing `me` or `my_groups` with nobody named: `view "mine" compares with me, who is not set; set ITIL_USER
  or run `itil db set me <user>``.
- A stored view the types or bounds now refuse: `view "x": <the kernel's reason>`. A bound can fail only here: it is
  counted after the view is resolved, so a view may pass on add.

## itil status
- `status set`, a key without a view or given twice: `there is no view "x"`, `view "x" is given twice`; more than
  one problem: `the dashboard is refused`, then a line each. Nothing changes.
- `status` shows a view that cannot run in its place, exit code 0 (`../find/status.md`).

## pack import with views
After `the import is refused; nothing changed`, one line per item: `view "x": the key cannot hold spaces`,
`view "x": it needs a name`, `view "x": there is no type "nosuch"`, `view "x": the file holds it twice`, or the key
in use with a different content (`../packs/README.md`).
