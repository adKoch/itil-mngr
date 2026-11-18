---
covers: [scripts/check.sh, scripts/lib/check_file_size.py, .claude/agents/reviewer.md]
reviewed: 2026-11-18
---
# Practice for reviewing a change

What reviews of M2 and M3 found that no check catches. It is description; the rules are in `.claude/rules/` and the
other pages.

## What the checks miss
- The lint group fails a Rust file over the hard ceiling only. A file over the soft limit (rule 11 of
  `.claude/rules/clean-code.md`) passes it: run `wc -l` on every touched `.rs` file and look for the one-line
  exception comment. The file limits hold for `scripts/**/*.py` too, which no check counts. Function length is
  linted for Rust only (`rust.md`).
- The `wiki` group compares agent definitions with wiki rule lines, not wiki pages with `.claude/rules/`. A page that
  describes a check names it and links the rule; it does not repeat the rule's numbers.
- A duplicate check in a reader or importer: test it with a key already stored with identical content as well as a
  new one.

## Trying a change by hand
- Every caller that runs `itil` with text it read elsewhere (the importer): try a title and a description that start
  with `-` (`../importers/markdown-records.md`).
- Every TOML reader must use `src/toml_problem.rs` for its errors (`../cli/README.md`). A probe: a file
  `key = "v"` and `name = ` gives `invalid string; expected ... (line 2)`.
- `record set` applies every `--set`, then every `--clear` (`../cli/records/README.md`); to reach its unreadable path
  give a
  value without `=` or a bad bool or number.
- A pack workflow: check each edge of the owner's chain (v0.1 plan, "M3 decisions") one by one with
  `itil record move` on a database of your own (`--db`); an extra edge is written in
  `../metamodel/itil-pack/workflows.md`.
- When the CLI stops using a storage call, look in the wiki for lines that say the caller then does something with it.
- To try trait commands: `db init`, `trait add <toml>`, `type add <toml>` using the trait, then `record create`.

## Merges and timing
- To see that a task branch merges: `git merge-tree --write-tree release/<x.y> <ref>` prints a tree id when clean.
  To run the checks on the result, make a detached worktree of the release branch, `git merge --no-commit --no-ff
  <ref>` in it, run `scripts/check.sh`, then `git worktree remove --force`.
- A branch that merged the release branch: diff from `git merge-base` with the release branch, so the merged
  commits are left out.
- A timing test passed alone is not evidence: loop it inside the full `scripts/check.sh` and, for a load test, beside
  a looping `cargo test --workspace` (stop the loop and its children by PID). Rules for such tests:
  `../testing/README.md`.
- More probes: `reviewing-probes.md`.
- `python3` is not on the host path: run `scripts/lib/*.py` with `nix develop -c python3 ...`.
