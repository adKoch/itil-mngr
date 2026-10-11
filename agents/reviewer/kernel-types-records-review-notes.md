# Kernel types and records: review notes (TSK-005, 2026-10-11)

- Serde field names of `RecordType` (`key`, `trait_keys`) differ from the approved design example in
  `wiki/pages/metamodel/README.md` (`type:`, `traits:`), and `RecordType` does not deny unknown fields: a type
  written with `traits:` deserialises with no traits and no error. Whoever writes packs or storage (TSK-006, M3)
  should keep the wiki example and the serde form the same.
- Splitting a long `Display` match into chained matches with `_ => next()` and a final `unreachable!` loses the
  compiler's exhaustiveness check: a new variant compiles and panics at runtime. Grouping variants into
  sub-enums keeps the check.
- No name is reserved for the base record fields (`id`, `type`, `state`, `title` ...): a trait or own field may be
  called `state`. Record JSON nests trait fields under `fields`, so serde does not collide, but ADR-005 says a
  field name is unique among all field names.
- `Schema::new` accepts a type that never went through `TypeCatalog::add`; with an empty workflow a record is
  created in state `""`.
- Probing the kernel API without touching tracked files: a scratch crate in `agents/reviewer/tmp-task/probe` with
  an empty `[workspace]` table and `kernel = { path = ... }`, run with
  `nix develop . --command bash -c 'cd agents/reviewer/tmp-task/probe && cargo run --offline'` (cargo is only in
  the dev shell).

## Round 2 (2026-10-11)
- `RecordType` and `Workflow` now refuse unknown keys; `Transition` and `FieldDefinition` (TSK-002) still accept
  and drop them, so a typo such as `requird: true` in an own field is silently lost. Worth one rule for every
  serialised kernel type when packs arrive (M3).
- The type example now lives in `wiki/pages/metamodel/types-and-records.md` in the serialised form; ADR-004 names no
  file shape, so the old `type:`/`traits:` example was description, not a rule.
