---
covers: [crates/acceptance/tests/fixtures/v01.db, crates/acceptance/tests/v02_support/mod.rs, crates/acceptance/tests/cli_schema2_migration.rs]
reviewed: 2026-11-18
---
# Tests on databases of an earlier release

A hand-written old row is not a real one: a rule added later may refuse what the old release accepted (the 0.1 pack
trait is stored as base, and 0.1 accepts an assignee 0.2 refuses).

- **Fixtures:** `crates/acceptance/tests/fixtures/v01.db` was made by the released 0.1.0 binary (schema 4); copy it,
  never edit it (`acceptance-0-2.md`). A schema-2 database is built by hand from the first two migrations
  (`acceptance.md`).
- **By hand, on a rule that touches stored data:** make a detached worktree at the old tag, build it with
  `nix develop -c cargo build -q -p cli`, create a database with its `target/debug/itil --db <file>`, run the new
  binary on the file, then `pack export` and `import` the same file (everything unchanged). Re-run it whenever a
  matching rule changes.
- **Planting stored values:** a test that guards old databases writes the refused value into the stored rows with
  `rusqlite` (as `crates/storage/tests/field_names.rs` does); it is not dropped when a write path starts refusing it.
- `sqlite3` is on no path: `nix develop -c python3 -c "import sqlite3; ..."` or `nix shell nixpkgs#sqlite`.
