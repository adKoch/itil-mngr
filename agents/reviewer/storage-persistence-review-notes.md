# Storage persistence: review notes (TSK-006, 2026-10-11)

- Storage rebuilds the library and catalog on every call by re-adding stored definitions through the kernel. A
  check that only looks one way therefore becomes permanent damage: `TraitLibrary` checks new trait fields against
  other traits only, not against types' own fields, so `add_trait`/`edit_trait` accepted a field named like a
  type's own field, and from then on `load_catalog` refused the type. Every record call and `remove_trait` then
  failed. Any rule the kernel checks when it reads data back must also be checked when that data is written.
- `wiki/pages/architecture/README.md` still says "Today the crates are empty shells and `itil` answers
  `--version` and `--help` only"; the kernel (TSK-002..005) and storage (TSK-006) are built. The page is outside
  the storage and kernel tasks' scope.
- The probe crate in `agents/reviewer/tmp-task/probe` can also depend on `storage = { path = ... }`; run it with
  `nix develop <worktree> -c cargo run --offline` from the probe folder. Its database files are relative to that
  folder, never the default path.

## Round 2 (2026-10-11)
- Fixed by `TypeCatalog::check_trait_fields(&fields)` (`TraitError::FieldNameTakenByType`); storage's `add_trait` and
  `edit_trait` call it. The trait library section of `wiki/pages/metamodel/README.md` does not name this check yet.
