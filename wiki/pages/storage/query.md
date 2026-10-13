---
covers: [crates/kernel/src/query.rs, crates/kernel/src/query/**, crates/storage/src/query.rs, crates/storage/src/query/**]
reviewed: 2026-10-13
---
# Record queries

Records are filtered, sorted and limited in the database, not by the caller (REQ-002 §2.2, TSK-031). Options
(TSK-036), indexes (TSK-037) and views (`views.md`) build on it.

## The query (kernel)
`kernel::Query` is serde, refuses unknown keys, and leaves out what it does not use:
```json
{ "types": ["incident"], "categories": ["active"], "tags": ["prod"], "title_contains": "checkout",
  "conditions": [ { "on": { "field": "priority" }, "test": { "le": 2 } },
                  { "on": { "builtin": "assignee" }, "test": "empty" } ],
  "sort": [ { "by": "updated", "descending": true } ], "limit": 10 }
```
- `types`, `states` and `categories` each match any of their items; every condition and every tag must hold,
  and one condition of each `any_of` group. States and categories become the (type, state) pairs of the types
  reached (all types when `types` is empty).
- An operand is a `field` of the types reached, a `builtin` value (`scope`, `assignee`, `assignment_group`,
  `due`), or `created` / `updated`. Tests: `eq`, `ne`, `lt`, `le`, `gt`, `ge` with a value, `empty`, `present`,
  `me`, `my_groups`; `{"now": "-24h"}` is a time relative to now (`views.md`).
- `ne` also matches a record without the value. On a list field `eq` means "holds the item", `ne` "does not".
- `title_contains` ignores case for ASCII letters only (SQLite `LIKE`); `%` and `_` match themselves.
- Records come in key order; `sort` goes first, key order breaks ties, and records without the value come last
  in either direction.

`Query::plan(&catalog, &library)` checks the query and gives a `QueryPlan`, or refuses (`QueryError`) naming the
part: an unknown type, a state or field no reached type has (a field of a type outside `types` is unknown), a
value not of the operand's kind, `lt`/`le`/`gt`/`ge` on anything but a number or datetime, sorting by a list, an
empty `any_of` group, `me`, `my_groups` or a relative time unresolved, a part over its bound (`views.md`). Field
names are unique across traits and types: a field has one kind.

## Answering it (storage)
`Database::query_records(&Query)` loads the definitions, plans the query, and runs one `SELECT` built from the plan
(`query/selection.rs`); every value from the query is a bound parameter, except field paths. Its error is
`RecordQueryError`: `Refused` (the kernel's `QueryError`) or `Storage`, like `BuiltinModeError`.

- Fields are read with `json_extract(fields, '$."name"')`, the path written in the SQL once the plan accepted the
  name, quotes escaped (`indexes::field_value_sql`): a bound path matches no index (`indexes.md`). Names written
  since TSK-046 are plain (`../metamodel/fields-and-traits.md`); an older stored name may hold `"`, which ends the
  path's label: it reads no value, without error, and escaped quotes keep the SQL valid.
  Built-in values come from their columns, so a test on one uses its index (`records_by_assignee` …,
  `builtin.md`), and a `types` filter the `(type, number)` index.
- Numbers compare as numbers (`json_extract` gives SQLite numbers; the value is bound as one); JSON
  `true`/`false` read as 1/0, so a bool binds as an integer.
- Datetimes compare as instants: the kernel turns the query's time into microseconds since the epoch
  (`kernel::microseconds_since_epoch`, jiff), and storage's SQL function `itil_instant` does the same to the
  stored text, so `+02:00` and `Z` times compare correctly. Text that is no time reads as no value.
  Wrapping a column in the function stops SQLite from using an index on it.

## Tests
`crates/kernel/src/query/tests.rs` (refusals, the JSON form, categories, instants), `crates/storage/tests/`
`query_filters.rs`, `query_values.rs` (built-ins, lists) and `query_sort_and_scale.rs`: 20,000 records, a query
matching 10 is timed against `all_records` (15 times faster in debug; asked: 4).
`src/query/tests.rs` reads `EXPLAIN QUERY PLAN`: an assignee, type or indexed field filter searches an index.
