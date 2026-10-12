# Trait restore (TSK-022 review, 2026-10-11)

- `restore` finds a removal's cleared values by position: the unbroken run of `field_cleared` events of the key
  just before its `trait_removed` entry. This holds only while `remove_trait` logs nothing else (no schema entry,
  no other record event) between clearing the records and logging `trait_removed`. A change to `removal.rs` that
  logs an event in between (for example a `type_changed` per detached type) silently drops the values a restore
  gives back. Check this order whenever `storage/src/removal.rs` changes.
- Type files take `trait_keys`, `own_fields`, and `[workflow]` with `states` and `transitions = [{from, to}]`.
  To exercise trait commands by hand: `db init`, `trait add <toml>`, `type add <toml>` using that trait, then
  `record create <type> --title X --set field=value`.
- Restore does not check records again. A record that entered a `required_on` state while the trait was gone may
  lack the value; its next change is refused until the value is filled (written in fields-and-traits.md).
