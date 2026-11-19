---
covers: [crates/kernel/src/traits/**]
reviewed: 2026-11-18
---
# Removing and restoring a trait

Split from `README.md` (fields and traits).

## Removing a trait
`plan_removal(key, types)` returns a `RemovalPlan` (the types, supplied by the caller, and the fields to clear)
and changes nothing; `remove` then removes. `TypeCatalog::plan_removal(key, &library)` finds the using types itself
and adds the `required_on` rules that name the fields (`RequiredOnRule`). `TypeCatalog::detach_trait(&removed)` drops
the trait and those fields from the types and their rules, so records can still move on. Storage adds the record
counts and clears the records (`../../storage/README.md`).

## Restoring a trait
A removal is undone from its log entry, `TraitRemoval` (the trait as removed and its `RemovalPlan`; serde, unknown
keys refused). `TypeCatalog::restore_trait(&removal, &mut library)` refuses a key present in the library
(`DuplicateKey`), a field name a trait or a type's own field took since, changing nothing; otherwise the trait comes
back custom at its version, and the types still present use it again with its `required_on` fields (appended to
their state's list). `plan_restore` answers the same without changing anything. `TraitRemoval::restoring_events`
turns the record's `FieldCleared` events of that removal into `FieldChanged` events (from the current value, none,
to the cleared one). Records are not re-checked: one moved into a rule's state meanwhile may lack the value.
