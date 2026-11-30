---
covers: [scripts/check.sh, crates/acceptance/**]
reviewed: 2026-11-30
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
Old-release databases, planted values and `sqlite3`: `../testing/old-databases.md`. Probes for this review:
- A name that reaches SQL text (index names, JSON paths) needs probes with `"`, `'`, `;` and `$.a[0]`; a `"` in
  a stored name ends SQLite's JSON path label, so the value reads as none, without error.
- The lint group counts function length (`rust.md`). Its baseline matches by file and name: a new function named
  like a listed one in the same file passes up to the listed length, so count it by hand (awk from the `fn` line
  to the closing brace). Check that an exception comment says why.
- A timing test prints its times only when it fails (`../testing/timing-and-load.md`): copy it with the assertion
  replaced by `false` and read the "took" lines in the throwaway worktree.
- Views and times: bounds are counted after a view is resolved (`../storage/query/view-running.md`),
  so probe a view for a user in many groups.
  Typed times can be fixed with `ITIL_NOW` and a POSIX `TZ` (`../cli/records/typed-times.md`); stored created and
  updated times still come from the clock, so binary tests write those relative to `Timestamp::now()`.
