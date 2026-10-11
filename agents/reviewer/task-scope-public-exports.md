# Task scope and crate-root re-exports (from the TSK-008 review, 2026-10-11)

- A kernel task that adds a public item in a submodule also needs `crates/kernel/src/lib.rs` (the `pub use` list) in its
  `scope`. TSK-008 scoped `traits/**` and `types/**` only, and the worker re-exported `RESERVED_FIELD_NAMES` from
  `lib.rs` outside scope. Planners: add `crates/kernel/src/lib.rs` when the goal adds public API.
- After TSK-008 merges, `wiki/pages/metamodel/types-and-records.md` (the `TypeCatalog::add` refusal list) does not yet
  name the reserved base-record field names; that page was in TSK-007's scope, not TSK-008's. The librarian should add
  "an own field named like a base record field (`RESERVED_FIELD_NAMES`)" there.
