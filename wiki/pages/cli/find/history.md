---
covers: [crates/cli/src/commands/records/history.rs, crates/cli/src/commands/records/history/**]
reviewed: 2026-11-18
---
# Record history

Split from `list.md`. `itil record history <record>`:

- Prints `time  change` per event, oldest first, the time and the times changed (a datetime field, the due)
  written for people, unquoted (`../records/times-for-people.md`): `created`, `field: old -> new` (`(none)` for
  no value),
  `title: "old" -> "new"`, `description: (none) -> "text"`, `tagged <tag>`, `untagged <tag>`, `moved a -> b`,
  a trait removal's `field: value -> (none), the trait <key> was removed`, and the links the record starts:
  `linked <kind> <key>`, `unlinked <kind> <key>` (`../../metamodel/relations.md`). JSON is an array of
  `{"at", "kind", "event"}`: `kind` is the event's serde tag (`title_changed`, `tagged` …) and `event` the stored
  event; a link event adds `target_key`.
- History merges `events_of` and `link_events_of` (storage keeps them apart) and sorts by time, read as a
  timestamp: as text `…:00Z` sorts after `…:00.5Z`. On equal times the record's own events come first.
  A record's incoming links are in the source record's history only.

