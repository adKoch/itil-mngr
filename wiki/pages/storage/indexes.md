---
covers: [crates/storage/src/indexes.rs, crates/storage/src/indexes/**, crates/storage/tests/indexes*.rs]
reviewed: 2026-11-18
---
# Indexes on request

REQ-002 §2.3 (TSK-037): any field, also of a custom trait, can be indexed so that queries testing it search the
index instead of reading every record. The commands: `../cli/setup/indexes.md`.

## Where they are kept
SQLite's own schema holds them; no table of ours lists them and no migration was needed (`builtin.md`: 0005 is the
one migration of 0.2). A field's index is named `records_by_field_<field>` (a quoted identifier, so any field name
gives a valid name) on the expression `json_extract(fields, '$."<field>"')`. `Database::indexes()` reads the index
names on `records` from `sqlite_schema`: the built-in columns' `records_by_<column>` (0005) first, as
`IndexedValue::Builtin`, in the kernel's order, then the field indexes by name, as `IndexedValue::Field`.

## Adding and removing
- `add_index(field)`, in one immediate transaction: the field must pass the query's own check (a `Query` with
  `present` on it is planned), so a field is indexed exactly when a query may test it; a trait field no type uses
  is unknown. Only then does its name reach SQL, quoted (`"` and `'` doubled).
- Refusals (`IndexError`, each naming the value): `UnknownField`, `AlreadyIndexed` (also a built-in value's name no
  field holds), `NotIndexed`, `BuiltinIndex` (removing a built-in column's index), `Refused` (another
  `QueryError`, a damaged catalog) and `Storage`.
- `remove_index(field)` drops the index; the field need not be known: removing its trait leaves the index, which
  stays harmless (its values read as NULL) until removed.
- Adding or removing logs no event: an index changes no record and no definition.

## Matching the query
SQLite uses an expression index only when the query holds the same expression, with the path written in the SQL:
`json_extract(fields, ?)` with the path bound does not match (EXPLAIN QUERY PLAN shows `SCAN records`).
`indexes::field_value_sql(field)` gives the expression, and both the index and the query (`query/README.md`) use it.
So does the exclusive-window check's query on a rule's key fields (`persisting/exclusive-windows.md`).

## Tests
`src/indexes/tests.rs` (a field name with both quote characters, listed whole), `tests/indexes.rs` (built-ins
listed, kept after reopening, refusals, queries after removal) and `src/query/tests.rs` (a query on an indexed
field searches the index, and scans once it is removed). TSK-046 refuses such names on write, so those fixtures
add a plain name and rename it in the stored rows, as a database written before holds it.
