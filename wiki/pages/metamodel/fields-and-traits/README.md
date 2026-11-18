---
covers: [crates/kernel/src/field/**, crates/kernel/src/validation/**, crates/kernel/src/traits/**, crates/kernel/src/problem.rs]
reviewed: 2026-11-18
---
# Fields and traits (built)

## Field validation
`kernel::validate(&[FieldDefinition], &FieldValues)` returns every `Problem` (field name plus a `Reason`: required,
wrong kind, not an allowed enum value, below min, above max, not after another field). Values are JSON; datetimes
are RFC 3339 strings, parsed with `jiff` (which also accepts a space separator and a bracketed zone annotation).
`required` means a value is present: an empty text passes (`--set holder=` is accepted).

- A definition is `name`, `kind` and the declared checks; it is serde (de)serialisable, and a list kind is written
  `{ list = "text" }`.
- An enum without declared values refuses every value; the trait library rejects such a definition.
- A JSON null counts as no value. `min`/`max` apply to number fields and to the items of a list of number, `values`
  to enum fields and lists of enum.
- `after` is skipped while either datetime is missing or invalid (an invalid one has its own problem).
- Traits and types validate by calling this function with their fields.

## Trait library
`kernel::TraitLibrary` holds `Trait`s (key, name, description, version, base or custom origin, fields; serde).
`add_base` accepts base traits (the ITIL pack supplies them, M3); `add_custom` adds custom ones.

- Refused: a repeated key, a field name of the base record (`RESERVED_FIELD_NAMES`: id, key, type, number, title,
  description, state, created_at, updated_at, tags; also for base traits and for a type's own fields, via
  `TraitError::FieldNameReserved`), a field name already in any trait (the error names field and owner), an enum field
  without values, a `min` or `max` that is not finite (NaN or infinity: `TraitError::LimitNotFinite`, names the
  field and the check; storage would write it as JSON null and lose it).
- A field name is plain (TSK-046): lowercase letters, digits, `_`, a letter first (`TraitError::FieldNameNotPlain`).
  Write only: `add_stored` (traits, types) skips it to load and restore; `edit` checks added names
  (`../development.md`).
- `TypeCatalog::check_trait_fields(&fields)` refuses a field name that a type's own field already holds
  (`TraitError::FieldNameTakenByType`); the library alone cannot see types, so the caller (storage) asks both.
- `edit(key, TraitEdit)` takes the complete new field list. Safe edits (ADR-005) are exactly: change name or
  description, add a field that is not `required`; the version grows by one. Removing, renaming or changing any
  part of an existing field is refused, as is every edit or removal of a base trait ("base traits are fixed").
- `add_base` and `add_custom` take `version` as given (a restore needs it).

## Removing and restoring
Removing a trait and undoing it from the log: `removal.md`.

## Items
| Item | What it covers |
|---|---|
| `removal.md` | Removing a trait and restoring it from the event log |
| `exclusive-windows.md` | A trait's exclusive time window rule (`Trait::exclusive`); finding overlapping open records |
