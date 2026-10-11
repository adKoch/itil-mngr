---
covers: [crates/storage/src/**]
reviewed: 2026-10-11
---
# Persisting changes

Storage never validates: each `Database` method loads the library and catalog (re-added through the kernel, so what is
read is checked again; stored JSON with unknown keys is refused), asks the kernel to accept the change and only then
writes the result and its events in **one immediate transaction** (`Database::write`; a refusal rolls back, so no row,
event or taken number is left). Times (`at`) are given by the caller.

- Every accepted change appends its event(s) in the same transaction as the change (ADR-006).
- Traits and types: `add_trait` (origin decides base or custom), `edit_trait`, `add_type`, `trait_library`,
  `type_catalog`.
- Packs: `load_pack(&Pack { traits, types }, at)` adds the traits as base traits (whatever their `origin`), then the
  types, each with its `trait_added` / `type_added` event, in one immediate transaction. The first trait or type
  the kernel refuses (invalid, or its key already present) is named in `PackError::Trait` / `PackError::Type` and
  nothing of the pack is kept. It runs its own transaction: `Database::write` bodies fail only with a
  `StorageError`, which has no variant naming the item. Base traits then refuse `edit_trait` and `remove_trait`
  (`TraitError::BaseTraitsAreFixed`, "base traits are fixed").
- Records: `create_record(type, NewRecord, at)` takes the number from `type_counters`, generates the UUID id and lets
  the kernel derive the key (`CHG-12`); `change_field`, `move_record`, `record` and `events_of` (oldest first) take the
  key or the id, and an unknown one is refused naming it (`UnknownRecord`). Events always refer to the id.
- Links: `add_link`, `remove_link`, `links_of`, `link_events_of`; see `../metamodel/relations.md`.
- Removal: `plan_trait_removal(key)` returns a `RemovalImpact` (the kernel's `RemovalPlan` with types, fields and the
  `required_on` rules, plus `records_holding_values` per type); `remove_trait(key, at)` removes the trait, detaches it
  from its types and their rules, clears the fields and logs one `field_cleared` event per cleared value (with the
  record, trait and old value) plus a `trait_removed` entry holding the trait and the plan. Undo (M3) reads these.

## Limits seen through the CLI
- One field per call: `change_field` is one transaction for one `FieldEdit`; there is no call taking several. A
  command that looped over it would not be atomic (the first edit stays saved when the second is refused, and a pair
  valid only together is refused by its order). `itil record set` therefore takes one `--set` or `--clear`. Several
  edits at once need a call where the kernel applies all of them and checks the final record once.
- No listing call: `itil record list` reads records by key `PREFIX-1..n` until one is unknown, one query each; this is
  correct only while numbers have no gaps (`../cli/records.md`).
