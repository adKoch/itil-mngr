---
covers: [crates/storage/src/**]
reviewed: 2026-11-18
---
# Removing and restoring a trait

- Removal: `plan_trait_removal(key)` returns a `RemovalImpact` (the kernel's `RemovalPlan` with types, fields and the
  `required_on` rules, plus `records_holding_values` per type); `remove_trait(key, at)` removes the trait, detaches it
  from its types and their rules, clears the fields and logs one `field_cleared` event per cleared value (with the
  record, trait and old value), then a `trait_removed` entry (`kernel::TraitRemoval`: the trait and the plan).
- Restore: `plan_trait_restore(key)` and `restore_trait(key, at)` return a `RestoreImpact` (the plan carried out,
  `records_getting_values` as keys). They read the newest `trait_removed` entry of the key (none:
  `TraitError::NeverRemoved`) and the run of the key's `field_cleared` events right before it, the removal's own.
  The kernel refuses a key or field name taken since (`TypeCatalog::restore_trait`); then the trait is inserted, the
  types saved, each value set again with a `field_changed` event (from none) and a `trait_restored` entry (the
  `TraitRemoval`) logged, in one transaction. Linear: one query per type, a map by id (`tests/trait_restore.rs`);
  shared `apply_and_log`.

## The order restore relies on
Restore finds the cleared values by position: the unbroken run of `field_cleared` events right before the key's
`trait_removed` entry. So `remove_trait` must log nothing else between clearing the records and logging
`trait_removed` (no schema entry, no other record event, for example a `type_changed` per detached type), or a restore
silently gives back fewer values. `tests/trait_removal.rs` guards the order; check it whenever `removal.rs` changes.
`builtin/assignment_move.rs` (`clear_then_log_removal`, TSK-035) removes 0.1's `assignment` trait with a copy of
the same steps and must keep the same order (`../builtin.md`); `tests/builtin_upgrade_left_alone.rs` restores it.

Restore does not check the records again. A record that entered a `required_on` state while the trait was gone may
lack the value; its next change is refused until the value is filled (`../../metamodel/fields-and-traits/README.md`).
