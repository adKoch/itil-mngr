---
covers: [crates/storage/src/query.rs, crates/storage/src/query/**]
reviewed: 2026-10-13
---
# Answering a query in SQL

Split from `README.md` (the kernel's `Query` and its checks).

## Answering it (storage)
`Database::query_records(&Query)` loads the definitions, plans the query, and runs one `SELECT` built from the plan
(`query/selection.rs`); every value from the query is a bound parameter, except field paths. Its error is
`RecordQueryError`: `Refused` (the kernel's `QueryError`) or `Storage`, like `BuiltinModeError`.

- Fields are read with `json_extract(fields, '$."name"')`, the path written in the SQL once the plan accepted the
  name, quotes escaped (`indexes::field_value_sql`): a bound path matches no index (`../indexes.md`). Names written
  since TSK-046 are plain (`../../metamodel/fields-and-traits/README.md`); an older stored name may hold `"`, which ends
  the
  path's label: it reads no value, without error, and escaped quotes keep the SQL valid.
  Built-in values come from their columns, so a test on one uses its index (`records_by_assignee` …,
  `builtin.md`), and a `types` filter the `(type, number)` index.
- Numbers compare as numbers (`json_extract` gives SQLite numbers; the value is bound as one); JSON
  `true`/`false` read as 1/0, so a bool binds as an integer.
- Datetimes compare as instants: the kernel turns the query's time into microseconds since the epoch
  (`kernel::microseconds_since_epoch`, jiff), and storage's SQL function `itil_instant` does the same to the
  stored text, so `+02:00` and `Z` times compare correctly. Text that is no time reads as no value.
  Wrapping a column in the function stops SQLite from using an index on it.

