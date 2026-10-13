# A new write-only rule and older test fixtures (TSK-046, 2026-10-13)

- A rule added on the write paths only (TSK-046's plain field names, refused by `add_custom`, `add_base`,
  `TypeCatalog::add`) breaks every test that builds its fixture through those paths with a name the rule now
  refuses, including tests merged into the release after the task branch was cut (TSK-037's quoted-name tests in
  `crates/storage/src/query/tests.rs` and `src/indexes/tests.rs`). The task branch passes; the merge fails.
- So run `scripts/check.sh` on the merge result, and grep the release branch for fixtures with such names.
- Such tests still guard something (old databases can hold the name): their fixture must plant the name in the
  stored rows (as `crates/storage/tests/field_names.rs` does with `rusqlite`), not be dropped.
