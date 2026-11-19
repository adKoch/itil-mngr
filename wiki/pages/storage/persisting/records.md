---
covers: [crates/storage/src/**]
reviewed: 2026-11-18
---
# Persisting records

The method shape (one immediate transaction, events in it) is in `README.md`.

- `create_record(type, NewRecord, at)` takes the number from `type_counters`, generates the UUID id and lets the kernel
  derive the key (`CHG-12`). A refused creation rolls back and takes no number, so a gap in numbers comes from the
  public `take_next_number`, not from a refusal.
- `change_record`, `change_fields`, `change_field`, `move_record`, `record` and `events_of` (oldest first) take the
  key or the id, and an unknown one is refused naming it (`UnknownRecord`). Events always refer to the id.
- Several edits are one change: `change_record(key, Vec<RecordEdit>, at)` has the kernel apply them in order (title,
  description, tags, fields and built-in values alike) and check the record they leave once, then saves the record
  and one event per edit that changed it in one transaction; a refusal lists every problem and saves nothing.
  `change_fields` takes field edits only and `change_field` one; all return only the events of edits that changed
  the record (`Option` for one edit), so a no-op edit logs nothing. `record_table::update` writes every
  column an event can change. The kernel gets the stored built-in modes and known names with every change
  (`../builtin.md`).
- Creating, changing and moving also refuse a window that overlaps an open record under an exclusive-window rule
  (`WindowConflict`, checked in the same transaction): `exclusive-windows.md`.
- A no-op edit still checks and rewrites the record, so on a record that is invalid under today's rules it is
  refused. `itil record set CHG-1 --clear <empty field>` prints `CHG-1 unchanged` and `history` shows no event.
- Clearing a name the type does not have is refused (`UnknownField`), even if the record holds it. That cannot
  strand a record: `edit_trait` refuses removing or renaming a field (`FieldRemovedOrRenamed`) and `remove_trait`
  clears the values first.
- Listing: `records_of_type(type)` (an unknown type is refused, `UnknownType`) and `all_records()` return records in
  key order, by prefix then number (`CHG-2` before `CHG-10`), in one query; gaps in the numbers do not matter.
  To filter, sort or limit, use `query_records(&Query)` (`../query/README.md`), which reads only the records it returns.

## Several edits: why one call
A command that looped over `change_field` would not be atomic: the first edit stays saved when the second is
refused, and a pair valid only together (moving a planned window earlier: the new end is before the old start) is
refused by its order. Use `change_record` (or `change_fields`) for several edits; `itil record set` uses
`change_record` and `itil record list` uses `query_records` (`../../cli/find/list.md`).
