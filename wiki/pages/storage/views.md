---
covers: [crates/kernel/src/views.rs, crates/kernel/src/views/**, crates/storage/src/views.rs, crates/storage/tests/views*.rs]
reviewed: 2026-10-13
---
# Views

A view is a saved query (REQ-002 §2.6, TSK-038): `record list --view urgent` runs the same query for everyone who
uses the database. The kernel's `Views` decides, storage keeps them, the CLI reads view files
(`../cli/find/views.md`). Like `query.md`, this page covers the kernel and storage sides.

## The view
`kernel::View` is serde and refuses unknown keys (ADR-011); the file, the stored row and `--json` hold the same:
```json
{ "key": "urgent", "name": "Urgent", "description": "",
  "query": { "categories": ["active", "new"],
             "any_of": [[ { "on": { "field": "priority" }, "test": { "le": 2 } },
                          { "on": { "field": "impact" }, "test": { "eq": 1 } } ]] } }
```
The query is `kernel::Query` (`query.md`); for views, TSK-038 added `any_of` and the test `"me"`, TSK-047 the test
`"my_groups"` and times relative to now.

## Checks (kernel)
- `Views::add(view, &catalog, &library)`: a key that is one word not in use, a name that is not blank, and a query
  the types accept (`Query::plan`), else `ViewError::Query { key, error }`:
  `view "odd": no type queried has a field "colour"`.
- `Views::add_stored` (rows read back) checks names only, so a trait removed since cannot stop views loading
  (`../metamodel/development.md`); such a view is refused when it runs.
- `Views::remove(key)` returns the view, or `ViewError::Unknown` (`there is no view "x"`).

## Running a view
Who runs a view, and when, is known only then. `Query::resolve(&Running { me, groups, now })` (`query/resolve.rs`)
gives the query as it runs. The CLI gives me (`../cli/setup/me.md`), me's groups (`People::groups_of`) and its
clock's time; the kernel reads neither (ADR-008).
- `me` becomes `eq` with the user, in `conditions` and in `any_of`. Me is compared as stored (TSK-044).
- `my_groups` becomes an `any_of` group of one `eq` per group of me, or joins its group's alternatives. With me in
  no group it holds for no record: the query gets `limit: 0` (`plan` refuses an empty group).
- With nobody named, a query testing `me` or `my_groups` is refused (`QueryError::MeNotSet`).
- `{"now": "-24h"}` as the value of `lt`, `le`, `gt` or `ge` is that time (`query/relative.rs`): a jiff span,
  friendly (`7d`, `-24h`, `0s`) or ISO 8601 (`-P1D`), a day counted as 24 hours. Months, years or other keys are
  unreadable; `eq` and `ne` refuse it. `plan` refuses all three unresolved (`MeNotSet`, `NowNotGiven`).
- `Views::add` resolves with stand-ins: user `me`, in group `group`, at the Unix epoch. So it checks only what
  me's groups are compared with: `my_groups` on a datetime is `due: expected a value of kind datetime`.

## Bounds
A view file lacks the option bounds of `record list` (`../cli/find/list.md`); SQLite fails on an expression over
1,000 terms deep. So `Query::plan` refuses, for every query, a part over its bound
(`query/bounds.rs`, TSK-038 review): at most 100 conditions, each `any_of` alternative counted (after resolving);
100 each of types, states, categories and tags; 10 sort keys; 1,000 title characters:
`view "big": a query holds at most 100 conditions`. The file's size has no bound (ADR-012).

## Storage
- The `views` table (migration 0005, `builtin.md`): the key in `name`, the `View` as JSON in `definition`.
- `views()`, `add_view(view, at)`, `remove_view(key, at)`; the error is `ViewsError` (`Refused` or `Storage`).
  Each change runs in one immediate transaction with its `view_added` / `view_removed` schema event, whose payload
  is the view. `add_view` plans the query against the stored types; reading back does not. A pack import adds
  views likewise (`import_pack_with_views`, `../cli/packs.md`).
- An `any_of` group becomes one bracketed `OR` among the `AND`s (`query/selection/condition.rs`).

## Tests
`crates/kernel/src/views/tests.rs`, `query/resolve/tests.rs`, `query/relative/tests.rs`, `query/bounds/tests.rs`,
`crates/storage/tests/views.rs` (reopening, events, refusals, `any_of` in SQL).
