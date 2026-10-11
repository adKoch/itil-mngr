# ITIL pack review (TSK-024 review, 2026-10-11)

- Check each pack workflow against the owner's chain in the v0.1 plan ("M3 decisions", item 2) edge by edge:
  for an arrow chain `a → b → c`, every listed edge must be a transition. Extra edges are worker choices to be
  written down in `wiki/pages/metamodel/itil-pack.md`; a missing one is a deviation. Round 1 missed incident
  `on_hold → resolved`. The quick way to see it is `itil record move` on your own `--db` file.
- When the CLI stops using a storage API, look for wiki lines that say "the caller then ..." about it.
  `wiki/pages/storage/README.md` "Opening" described `created_file()` as the CLI's pack trigger.
- To check that a task branch merges cleanly: `git worktree add --detach <dir> release/<x.y>`, then
  `git merge --no-commit --no-ff <ref>` inside it, then run `scripts/check.sh` there. This changes nothing on the
  branches.
