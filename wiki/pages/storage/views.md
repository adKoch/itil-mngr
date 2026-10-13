---
covers: [crates/kernel/src/views.rs, crates/kernel/src/views/**, crates/storage/src/views.rs, crates/storage/tests/views*.rs]
reviewed: 2026-10-13
---
# Views

A view is a saved query (REQ-002 §2.6, TSK-038): `record list --view urgent` runs the same query for everyone who
uses the database. Managed data like scopes: the kernel's `Views` decides, storage keeps them, the CLI reads view
files (`../cli/find/views.md`). Like `query.md`, this page covers the kernel and storage sides.

## The view
`kernel::View` is serde and refuses unknown keys (ADR-011); the file, the stored row and `--json` hold the same:
```json
{ "key": "urgent", "name": "Urgent", "description": "",
  "query": { "categories": ["active", "new"],
             "any_of": [[ { "on": { "field": "priority" }, "test": { "le": 2 } },
                          { "on": { "field": "impact" }, "test": { "eq": 1 } } ]],
             "sort": [ { "by": { "field": "priority" } } ], "limit": 20 } }
```
The query is `kernel::Query` (`query.md`); TSK-038 added `any_of` and the test `"me"` to it for views.

## Checks (kernel)
- `Views::add(view, &catalog, &library)`: a key that is one word not in use, a name that is not blank, and a query
  the types accept (`Query::plan`), else `ViewError::Query { key, error }`:
  `view "odd": no type queried has a field "colour"`.
- `Views::add_stored` (rows read back) checks the names only, not the query: a trait removed since would otherwise
  stop every view from loading (`../metamodel/development.md`). Such a view is refused when it runs.
- `Views::remove(key)` returns the view, or `ViewError::Unknown` (`there is no view "x"`).

## Me
- `Test::Me` is "equal to the user who runs the command" (`../cli/setup/me.md`). That user is not known when the
  view is added, so `Views::add` checks the query with the stand-in text `"me"`: only the kind is checked, and `me`
  on a number field is refused as `priority: expected a value of kind number`.
- `Query::resolve_me(Some(user))` (`query/me.rs`) turns every `me`, in `conditions` and in `any_of`, into `eq`
  with the user; with `None` a query that tests me is refused (`QueryError::MeNotSet`).
- Me is compared as stored: a me with spaces inside matches no record (TSK-044 stores me as given).

## Bounds
A view file is read whole, without the option bounds of `record list` (`../cli/find/list.md`), and SQLite fails on
an expression over 1,000 terms deep. So `Query::plan` refuses, for every query, a part over its bound
(`query/bounds.rs`, TSK-038 review): at most 100 conditions, each `any_of` alternative counted; 100 each of
types, states, categories and tags; 10 sort keys; 1,000 title characters. The refusal names the part and the view:
`view "big": a query holds at most 100 conditions`. The file's size has no bound (ADR-012).

## Storage
- The `views` table (migration 0005, `builtin.md`): the key in `name`, the `View` as JSON in `definition`.
- `views()`, `add_view(view, at)`, `remove_view(key, at)`; the error is `ViewsError` (`Refused` or `Storage`, like
  `ScopesError`). Each change runs in one immediate transaction with its `view_added` / `view_removed` schema event,
  whose payload is the view. `add_view` plans the query against the stored types; reading back does not.
- An `any_of` group becomes one bracketed `OR` of its conditions, each in brackets, among the `AND`s
  (`query/selection/condition.rs`).

## Tests
`crates/kernel/src/views/tests.rs`, `query/me/tests.rs`, `query/bounds/tests.rs`, and `crates/storage/tests/views.rs`
(read back after reopening, events, refusals, `any_of` answered by the database).
