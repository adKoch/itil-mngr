---
covers: [crates/kernel/src/exclusive.rs, crates/kernel/src/exclusive/**]
reviewed: 2026-11-18
---
# Exclusive time windows

A trait can declare that records sharing the values of its key field(s) must not hold overlapping time windows
while they are open (REQ-003 §2.1, TSK-049). The rule is general; the pack's reservations are one use of it.

## The rule on a trait
`Trait::exclusive` is an optional `kernel::ExclusiveWindow`: `on` (the key field names), `start` and `end` (two
datetime fields). It is part of the trait's serde form, so stored definitions, `trait show --json` and pack
import and export carry it; in a pack it is a `[traits.exclusive]` table, and in the trait file of
`itil trait add` the same keys under `[exclusive]` (TSK-057, `../../cli/traits.md`):
```toml
[traits.exclusive]
on = ["resource"]
start = "start"
end = "end"
```
In JSON: `"exclusive": {"on": ["resource"], "start": "start", "end": "end"}`. Unknown keys are refused (ADR-011).

- Checked whenever the library adds a trait (`add_base`, `add_custom`, `add_stored`): every named field must be
  the trait's own, and start and end must be two different datetime fields. Refusals name the rule ("exclusive
  window: ...") and the field: `ExclusiveFieldUnknown`, `ExclusiveWindowNotDatetime`, `ExclusiveWindowEmpty`,
  `ExclusiveWithoutKey`.
- A trait stored before 0.3 has no `exclusive` key; it reads back as `None`, and `None` is not written, so its
  stored JSON stays byte for byte the same (ADR-011). Checking on `add_stored` is therefore safe.
- `edit` keeps the rule as it is: `TraitEdit` cannot change it, and the fields it names can neither be removed
  nor changed by a safe edit. Base traits stay fixed.

## Finding conflicts
`rule.conflicts(&record, &others, &catalog)` returns the records of `others` whose window overlaps `record`'s.
The kernel reads no database and no clock: the caller (storage, TSK-050;
`../../storage/persisting/exclusive-windows.md`) chooses `others`.

- Windows are half-open, `[start, end)`: one ending at 12:00 and one starting at 12:00 do not conflict.
- Both records must be open: in a state of category `new` or `active` (`types/type-example.md`). A `waiting`,
  `done` or `cancelled` record neither holds nor asks for a window; so does a record whose type or state the
  catalog does not know.
- Keys compare as JSON values, all of `on` together. A record with a missing (or null) key value, a missing
  time, or a time that does not parse holds no window; the field's own validation reports the bad value.
- The record itself (same `id`) is skipped, so a caller may pass the stored version of a record being changed.
- "Expired" needs no clock here: a window that ended before the asked one starts simply does not overlap.

Tests: `crates/kernel/src/exclusive/tests.rs` (overlap) and `tests/rules.rs` (the rule on a trait).
