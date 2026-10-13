# Trying a change against a database made by an older release

Learned in TSK-030 review (2026-10-13).

- A storage test that inserts a hand-written 0.1 row is not the whole story: make a real one. Make a detached
  worktree at the old tag (`git worktree add --detach agents/reviewer/tmp-task/wt01 v0.1.0`), build it with
  `nix develop -c cargo build -q -p cli` (about a minute or two), create a database with the old
  `target/debug/itil --db <file>` (any `record create` makes the pack), then run the new binary on the same file.
- Then try `pack export` + `pack import` of the same file (should be all unchanged), and import an export of a fresh
  database of the new release: a pack whose content changed shows "the key is in use with a different content".
- `type add` probes for a workflow `[workflow.categories]` table: unknown name (parse error with line), missing
  state, empty table, a category for a state that does not exist, no table at all (derived, accepted).
- Remove both worktrees with `git worktree remove --force` afterwards.
- `sqlite3` is in neither the host path nor the dev shell. To look inside a database file (tables, indexes, column
  values after a migration): `nix develop <repo> -c python3 -c "import sqlite3; c = sqlite3.connect('<file>'); ..."`
  (`pragma index_list(records)` lists the indexes). Learned in TSK-042 review (2026-10-13).
