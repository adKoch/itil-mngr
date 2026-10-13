---
covers: [crates/cli/src/commands/records/list.rs, crates/cli/src/commands/records/list/**, crates/cli/src/commands/records/history.rs, crates/cli/src/commands/records/history/**]
reviewed: 2026-10-13
---
# Listing records and their history

Split from `../records.md` (the other `itil record` commands).

## record list
`itil record list [--type T] [--state S] [--trait K] [--where FILTER]... [--category C]... [--tag X]...
[--assignee U | --unassigned] [--scope S] [--due-before TIME] [--text T] [--sort [-]NAME]... [--limit N]`

- `--view KEY` runs a saved view instead of these options (`views.md`).
- Prints `key  state  title`; JSON is an array of records. Records come in key order (prefix, then number:
  `CHG-2` before `CHG-10`), so types are in prefix order, not catalog order.
- The command builds one `kernel::Query` and prints what storage's `query_records` returns (`../../storage/query.md`,
  TSK-031). It filters nothing itself (`list.rs`, `list/filters.rs`, `list/reading.rs`).
- `--type` and `--trait` name the query's types; a trait no type uses lists nothing, without a query.
  An unknown type or trait is refused here; everything else is checked by the kernel's `Query::plan`.
- `--where name<op>value` with `=`, `!=`, `<`, `<=`, `>`, `>=` (the first operator character ends the name).
  `name=` tests for no value, `name!=` for any value. The value is read by the field's kind like `--set`
  (`values.rs`, `../records.md`); a list field is tested by one item of its item kind.
- A name (in `--where` and `--sort`) is a field of the types reached (all types without `--type` or `--trait`),
  else a built-in value (`scope`, `assignee`, `assignment_group`, `due`), else `created` / `updated` (or
  `created_at` / `updated_at`); any other name goes to the kernel as a field, which refuses it as unknown.
  The title and other base values are not names; `--text` searches the title.
- `--assignee`, `--unassigned`, `--scope` test the built-in values; `--due-before` is `due < TIME`.
  `--text` is the query's `title_contains` (ASCII letters in any case). `--category` takes the state categories.
- `--sort -name` sorts descending; keys apply in order, key order breaks ties, and records without the value come
  last. `--sort` takes values starting with `-` (clap `allow_hyphen_values`).
- Bounds, checked before the database is opened (TSK-031 review): `--where`, `--category` and `--tag` at most 50
  times each, `--sort` 10, `--text` 1,000 characters (`list/filters.rs`). Over one:
  `--tag can be given at most 50 times`.
- Refusals, exit code 1: an unreadable filter (`"x" is not a filter such as name=value …`) or value
  (`priority: "high" is not a number`) lists each one; an unknown category names the known ones; the kernel's
  `QueryError` is passed on as one line (`no type queried has a field "colour"`, `due: expected a value of kind
  datetime`, `configuration_item: a text has no order; …`, `no type queried has a state "x"`).

## record history
- Prints `time  change` per event, oldest first: `created`, `field: old -> new` (`(none)` for no value),
  `title: "old" -> "new"`, `description: (none) -> "text"`, `tagged <tag>`, `untagged <tag>`, `moved a -> b`,
  a trait removal's `field: value -> (none), the trait <key> was removed`, and the links the record starts:
  `linked <kind> <key>`, `unlinked <kind> <key>` (`../../metamodel/relations.md`). JSON is an array of
  `{"at", "kind", "event"}`: `kind` is the event's serde tag (`title_changed`, `tagged` …) and `event` the stored
  event; a link event adds `target_key`.
- History merges `events_of` and `link_events_of` (storage keeps them apart) and sorts by time, read as a
  timestamp: as text `…:00Z` sorts after `…:00.5Z`. On equal times the record's own events come first.
  A record's incoming links are in the source record's history only.

## Tests
`crates/cli/tests/records_list_and_history.rs`, `records_filters.rs` and `records_filters_refusals.rs` (a pack
database from `records_filters_support.rs`: four records that differ in every filtered value); unit tests in
`list/filters/tests.rs` (bounds, built-in options, categories) and `list/reading/tests.rs` (operators, names).
