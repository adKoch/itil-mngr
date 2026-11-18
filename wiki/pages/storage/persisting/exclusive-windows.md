---
covers: [crates/storage/src/exclusive.rs, crates/storage/src/exclusive/**, crates/storage/tests/exclusive*.rs]
reviewed: 2026-11-18
---
# Exclusive windows on write

REQ-003 §2.1, TSK-050. The rule on a trait and what overlaps: `../../metamodel/fields-and-traits/exclusive-windows.md`.
Storage chooses which records the kernel compares and refuses the write.

## When it is checked
`create_record`, `change_record` (and so `change_fields`, `change_field`) and `move_record` check the record as the
kernel leaves it, in the same immediate transaction as the write, before anything is written
(`exclusive::Rules::check`). For each trait of the record's type with a rule, the rule is checked only when the
write asks for a window anew:
- a new record that is open (state of category `new` or `active`);
- a change of a key, start or end field (any of them, by JSON value) while the record stays or becomes open;
- a move from a state that is not open (`waiting`, `done`, `cancelled`) to an open one.

A title edit, or a move between two open states, is not checked. So records that overlapped before their type
gained the rule (or before the rule was stored) stay as they are and can still be edited; changing a window of one
of them is refused while it overlaps. Nothing re-checks stored records when a rule appears (out of scope of
TSK-050).

## The refusal
`StorageError::WindowConflict { held: Vec<HeldWindow> }`, its own variant so the CLI can tell a conflict from the
kernel's refusals. Each `HeldWindow` has the open record's `id`, `key`, the rule's `trait_key`, `on` (its key
values by field name), `start` and `end` as stored, and `holder` (TSK-053): the trait's first `user_reference`
field, else the assignee, else `None`. Every conflicting record is named once, in the order found. Message:
`the window overlaps open records with the same key: RSV-1 from 2026-11-18T10:00:00Z to 2026-11-18T12:00:00Z`; the
CLI prints its own lines, exit code 3 (`../../cli/errors/records.md`).
A refused creation rolls back like any other: no row, no event, no number taken.

## Finding the candidates: one query
`exclusive/candidates.rs` builds one `SELECT` over `records`: not the record itself, `type IN` the types using the
trait, `state IN` the states open in any of them, and each key field equal to the record's value, read with
`indexes::field_value_sql` so an index on the key field (`../indexes.md`, `itil index add resource`) serves it
(EXPLAIN QUERY PLAN shows `USING INDEX records_by_field_resource`; `src/exclusive/tests.rs`). Without such an index
SQLite reads the types' records through `(type, number)`; the owner adds the index when that matters.

- Times are not compared in SQL: stored datetimes may carry different offsets. The kernel's `conflicts` compares
  the candidates' windows and each one's own state category.
- Key values are bound as `json_extract` gives them: text, integer or real, 1/0 for a bool, compact JSON text for
  an array or object. A record without a key value holds no window and runs no query.
- Records of every type that uses the trait are compared with each other, not only those of the record's type.

## Two writers
The check reads inside the immediate (write-locked) transaction, so a second process waits for the first to commit
and then sees its record: of two connections creating the same window at once, exactly one is written and the other
gets `WindowConflict` (`tests/exclusive_windows_concurrent.rs`, 20 rounds a run; looped 30 times when written).

## Tests
`tests/exclusive_windows.rs` (creation, every conflict named, key/end changes, reopening, rules added later: the
trait's stored JSON gains `exclusive` through `rusqlite`) with builders in `tests/exclusive_support.rs`, included
by `#[path]`; as a test target of its own it holds no tests. `tests/exclusive_holders.rs`: holder and `on`.
