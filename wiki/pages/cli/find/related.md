---
covers: [crates/cli/src/commands/records/related.rs, crates/storage/src/related.rs, crates/storage/tests/related.rs, crates/cli/tests/records_related.rs]
reviewed: 2026-10-13
---
# Related records

`itil record related <record>` (REQ-002 §2.7, TSK-040) lists the open records that share the record's service,
configuration item or scope, so the record to link is found in one command. The record is named by key or id;
an unknown one is refused like `record show`: `there is no record "CHG-9"`, exit code 1.

## What counts as related
- Shared: the fields `service` and `configuration_item` (the pack's `service_context` trait,
  `../../metamodel/itil-pack/README.md`) and the built-in `scope` (`../../metamodel/builtin-traits/README.md`). A value
  is shared
  when both records hold the same text; only text values count, so a custom field of another kind with one of these
  names shares nothing. A type without the fields shares only its scope.
- Open: a state whose category is not `done` or `cancelled` (new, active, waiting). The record itself is never
  listed; a record holding none of the three values has no related records.
- Linked: a link joins the two records in either direction (`../links.md`); such a record is still listed, marked.
  No ranking and no fuzzy matching (out of scope); records come in key order like `record list`.

## Output
- Text, one line each: `INC-1  new           Checkout down  shares configuration_item=pg-main-01, linked`
  (key, state, title as in `list.md`, then every shared `name=value` in the order service, configuration item,
  scope, then `, linked`). None: `no related records`.
- JSON: an array of `{"key", "id", "record", "shared", "linked"}`: `record` is the record as `record list` gives
  it, `shared` an object of name to value (`{"configuration_item": "pg-main-01"}`), `linked` a bool.

## Storage
`Database::related_records(key_or_id)` (`crates/storage/src/related.rs`) answers in one `SELECT`: the open
(type, state) pairs come from the catalog's categories, the shared values are bound and joined with `OR`, the
fields read with `indexes::field_value_sql` (so an index on `configuration_item` serves it, `../../storage/indexes.md`)
and the scope from its column. It returns `SharingRecord { record, shared: Vec<SharedValue>, linked }`; the
`linked` mark comes from the link table, both directions. It is its own module, not part of `query`
(`../../storage/query/README.md`): a query ANDs its conditions, sharing needs any of them.

## Tests
`crates/storage/tests/related.rs` (shared values, done and cancelled left out, links both ways, unknown record) and
`crates/cli/tests/records_related.rs` (the pack: text, JSON, nothing related, unknown record).
