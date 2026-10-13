---
covers: [crates/cli/src/commands/records/list.rs, crates/cli/src/commands/records/history.rs, crates/cli/src/commands/records/history/**]
reviewed: 2026-10-13
---
# Listing records and their history

Split from `../records.md` (the other `itil record` commands). Filters, sort and limit of `record list` are added here.

- **list** prints `key  state  title`, types in catalog order and each by number; JSON is an array of records.
  Each type's records come from storage's `records_of_type` (one query, gaps in the numbers do not matter).
  `--trait` keeps the types that use the trait; an unknown type or trait is refused.
- **history** prints `time  change` per event, oldest first: `created`, `field: old -> new` (`(none)` for no value),
  `title: "old" -> "new"`, `description: (none) -> "text"`, `tagged <tag>`, `untagged <tag>`, `moved a -> b`,
  a trait removal's `field: value -> (none), the trait <key> was removed`, and the links the record starts:
  `linked <kind> <key>`, `unlinked <kind> <key>` (`../metamodel/relations.md`). JSON is an array of
  `{"at", "kind", "event"}`: `kind` is the event's serde tag (`title_changed`, `tagged` …) and `event` the stored
  event; a link event adds `target_key`.
- History merges `events_of` and `link_events_of` (storage keeps them apart) and sorts by time, read as a
  timestamp: as text `…:00Z` sorts after `…:00.5Z`. On equal times the record's own events come first.
  A record's incoming links are in the source record's history only.

