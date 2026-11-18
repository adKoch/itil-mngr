---
covers: [scripts/check.sh, crates/acceptance/**]
reviewed: 2026-10-13
---
# Probes that found what the checks missed

Reviews of release 0.2 (reviewer notes, folded in here). It is description; `reviewing.md` has the first set.

## After a merge
- The word limit and the fixtures break only on the merge result. Two tasks that each add to one wiki page can pass
  the 600-word check apart and fail it together; a rule added on the write paths (a field name refused by
  `add_custom`, `add_base`, `TypeCatalog::add`) fails every test merged later whose fixture uses such a name. So run
  `scripts/check.sh` (at least `--group wiki`) in a detached worktree with the task merged, not only `git merge-tree`.
- A test that still guards old databases must plant the refused name in the stored rows (as
  `crates/storage/tests/field_names.rs` does with `rusqlite`), not be dropped.
- Parallel command groups conflict on adjacent `use` lines of `cli.rs`: keep both; rustfmt wants single-name `use`
  lines sorted, or the lint group fails on the merge (ADR-012).

## Wiki changes of a task
- Compare every page a task adds under `wiki/` with its `scope:`; ADR-012 covers a page made untrue, not a new page
  and its index line. Check that a pointer names a section that exists (`grep -n "^#"`).
- A page moved one folder down changes what its bare references (`README.md`) mean: grep it for every backticked
  `*.md`. A task that adds a command leaves the lists in `../cli/commands.md` (item 5) short unless it edits them.

## Real data and old releases
- A hand-written old row is not a real one. Make a detached worktree at the old tag, build it with
  `nix develop -c cargo build -q -p cli`, create a database with its `target/debug/itil --db <file>`, and run the new
  binary on the file; try `pack export` then `import` of the same file (all unchanged). A 0.1 file stores the pack
  trait as base and accepts values 0.2 refuses (an unknown assignee). Re-run it whenever a matching rule changes.
- `sqlite3` is on neither path: `nix develop -c python3 -c "import sqlite3; ..."` or `nix shell nixpkgs#sqlite`.
- A name that reaches SQL text (index names, JSON paths) needs probes with `"`, `'`, `;` and `$.a[0]`; a `"` in
  a stored name ends SQLite's JSON path label, so the value reads as none, without error.
- Count the length of every touched function, not only new ones (awk from the `fn` line to the closing brace).
- A timing test prints its times only when it fails: copy it with the assertion replaced by `false` and read the
  "took" lines in the throwaway worktree. Stop a `cargo test` load loop by PID.
- Views and times: bounds are counted after a view is resolved (`../storage/query/view-running.md`),
  so probe a view for a user in many groups.
  The binary has no clock override: binary tests write times relative to `Timestamp::now()`.
