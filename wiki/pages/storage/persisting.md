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
- Imports: `import_pack(&Pack, at)` (`pack_import.rs`) keeps each trait's own origin, skips items stored with
  identical content as unchanged, and checks every item before writing, so `ImportError::Conflicts` lists each
  conflict and nothing is kept; it runs its own immediate transaction for the same reason as `load_pack`. The CLI
  side is `../cli/packs.md`.
- Records: `create_record(type, NewRecord, at)` takes the number from `type_counters`, generates the UUID id and lets
  the kernel derive the key (`CHG-12`); `change_fields`, `change_field`, `move_record`, `record` and `events_of`
  (oldest first) take the key or the id, and an unknown one is refused naming it (`UnknownRecord`). Events always
  refer to the id.
- Several edits are one change: `change_fields(key, Vec<FieldEdit>, at)` has the kernel apply them in order and check
  the record they leave once, then saves the record and one `field_changed` event per changed field in one
  transaction; a refusal lists every problem and saves nothing. `change_field` is the one-edit form; both return
  only the events of edits that changed a value (`Option` for one edit), so a no-op edit logs nothing.
- Listing: `records_of_type(type)` (an unknown type is refused, `UnknownType`) and `all_records()` return records in
  key order, by prefix then number (`CHG-2` before `CHG-10`), in one query; gaps in the numbers do not matter.
- Links: `add_link`, `remove_link`, `links_of`, `link_events_of`; see `../metamodel/relations.md`.
- Removal: `plan_trait_removal(key)` returns a `RemovalImpact` (the kernel's `RemovalPlan` with types, fields and the
  `required_on` rules, plus `records_holding_values` per type); `remove_trait(key, at)` removes the trait, detaches it
  from its types and their rules, clears the fields and logs one `field_cleared` event per cleared value (with the
  record, trait and old value) plus a `trait_removed` entry (`kernel::TraitRemoval`: the trait and the plan).
- Restore: `plan_trait_restore(key)` and `restore_trait(key, at)` return a `RestoreImpact` (the plan carried out,
  `records_getting_values` as keys). They read the newest `trait_removed` entry of the key (none:
  `TraitError::NeverRemoved`) and the run of the key's `field_cleared` events right before it: the removal's own,
  as one transaction logs them in a row (`restore/removal_log.rs`). The kernel refuses a key or field name taken
  since (`TypeCatalog::restore_trait`); then the trait is inserted, the types saved, each value set again with a
  `field_changed` event (from none) and a `trait_restored` entry (the `TraitRemoval`) logged, in one transaction.

## Several edits: why one call
A command that looped over `change_field` would not be atomic: the first edit stays saved when the second is
refused, and a pair valid only together (moving a planned window earlier: the new end is before the old start) is
refused by its order. Use `change_fields` for several edits; `itil record set` and `itil record list` use it and
the listing calls (`../cli/records.md`).
