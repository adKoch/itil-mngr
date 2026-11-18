---
covers: [crates/kernel/src/problem.rs, crates/kernel/src/validation/**, crates/kernel/src/records/**]
reviewed: 2026-10-13
---
# Changing the kernel

Practice found in the reviews of the built kernel (TSK-002 to TSK-006). It is description; the rules are in
`README.md`, `.claude/rules/clean-code.md` and the ADRs.

## Rules
- **Rule (ADR-011):** every kernel type that is stored, exported or imported refuses unknown keys when read.
- **Rule (ADR-011):** a rule checked when stored data is read back is also checked when the data is written.

## Checks on write and on read
Storage rebuilds the trait library and the type catalog from stored definitions on every call, by adding them again
through the kernel. A rule the kernel checks only when data is read back therefore turns a missed check at write time
into a database that no longer loads. Example: trait fields were once checked against other traits only, so a trait
field named like a type's own field was stored, and then loading the catalog refused the type and every record call
failed. `check_trait_fields` closed it. When a rule exists on one path, check that the other path has it, and test
the write path.

The reverse holds for a rule added later: checked on read it would stop older databases from opening. Such a
rule goes in `add_base` / `add_custom` / `TypeCatalog::add` and is left out of `add_stored`, which storage uses
to load and a restore uses to bring a trait back (plain field names, TSK-046; `fields-and-traits/README.md`). A storage
test edits the database file with `rusqlite` to hold an older name (`crates/storage/tests/field_names.rs`).

## Serialised kernel types
- `RecordType`, `Workflow`, `Transition`, `Record`, `Trait` and `FieldDefinition` refuse unknown keys when read
  (the first rule above); a type left permissive drops a typo (`requird: true`) without a sound.
- The serde form is what packs and storage write; keep the example in `types/type-example.md` equal to it.
- The base record's field names are reserved (`RESERVED_FIELD_NAMES`, checked in `check_own_fields`, so traits, base
  traits and a type's own fields all refuse them). Record JSON nests trait fields under `fields`, so serde would not
  clash, but ADR-005 asks for unique field names.

## Code shape
- Keep an error enum's `Display` exhaustive: one `match` listing every variant, each arm a one-line `format!` or a
  call to a small message function. A catch-all arm or `unreachable!` loses the compiler's check, so a new variant
  would panic at run time (`TraitError` and `TypeError` follow this).
- A NaN `min` or `max` (possible from TOML, not JSON) never equals itself, so the trait edit check, which compares
  whole definitions, would refuse every later edit of that trait. `check_own_fields` now refuses a non-finite
  `min`/`max` for traits and types alike, so none is stored.
