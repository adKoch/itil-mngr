---
covers: [crates/kernel/src/views.rs, crates/kernel/src/views/**, crates/storage/src/views.rs, crates/storage/tests/views*.rs]
reviewed: 2026-11-18
---
# Views

A view is a saved query (REQ-002 §2.6, TSK-038): `record list --view urgent` runs the same query for everyone who
uses the database. The kernel's `Views` decides, storage keeps them, the CLI reads view files
(`../../cli/find/views.md`). Like `README.md`, this page covers the kernel and
storage sides; the run-time part is `view-running.md`.

## The view
`kernel::View` is serde and refuses unknown keys (ADR-011); the file, the stored row and `--json` hold the same:
```json
{ "key": "urgent", "name": "Urgent", "description": "",
  "query": { "categories": ["active", "new"],
             "any_of": [[ { "on": { "field": "priority" }, "test": { "le": 2 } },
                          { "on": { "field": "impact" }, "test": { "eq": 1 } } ]] } }
```
The query is `kernel::Query` (`README.md`); for views, TSK-038 added `any_of` and the test `"me"`, TSK-047 the test
`"my_groups"` and times relative to now.
`columns` (TSK-058): a list of operands (`[{ "field": "holder" }]`) the text rows of `itil status` show; serde
default and skipped when empty, so a view stored before reads back without any and is written back as it was.

## Checks (kernel)
- `Views::add(view, &catalog, &library)`: a key that is one word not in use, a name that is not blank, and a query
  the types accept (`Query::plan`), else `ViewError::Query { key, error }`:
  `view "odd": no type queried has a field "colour"`. Each column must be a value of the queried types (planned
  as a `present` condition on the query's types), else `ViewError::Column`:
  `view "odd", column: no type queried has a field "colour"`. At most `MOST_COLUMNS` (10) columns, else
  `ViewError::TooManyColumns`: `view "odd" shows at most 10 columns`.
- `Views::add_stored` (rows read back) checks names only, not the query or columns, so a trait removed since cannot
  stop views loading (`../../metamodel/development.md`); a query such a trait no longer allows is refused when the
  view runs, while a column whose field is gone still runs and prints `-`.
- `Views::remove(key)` returns the view, or `ViewError::Unknown` (`there is no view "x"`).

## Running a view
Who runs a view and when is known only then: `Query::resolve` turns `me`, `my_groups` and `{"now": …}` into plain
tests, and the bounds are checked after that (`view-running.md`). `Views::add` resolves with stand-ins (user `me`, in
group `group`, at the Unix epoch), so it checks only what me's groups are compared with.

## Storage
- The `views` table (migration 0005, `builtin.md`): the key in `name`, the `View` as JSON in `definition`.
- `views()`, `add_view(view, at)`, `remove_view(key, at)`; the error is `ViewsError` (`Refused` or `Storage`).
  Each change runs in one immediate transaction with its `view_added` / `view_removed` schema event, whose payload
  is the view. `add_view` plans the query against the stored types; reading back does not. A pack import adds
  views likewise (`import_pack_with_views`, `../../cli/packs/README.md`).
- An `any_of` group becomes one bracketed `OR` among the `AND`s (`query/selection/condition.rs`).

## Tests
`crates/kernel/src/views/tests.rs`, `crates/storage/tests/views.rs` (reopening, events, refusals, `any_of` in SQL).
