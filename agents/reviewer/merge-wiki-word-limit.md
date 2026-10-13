# Wiki word limit after a merge

- A wiki page that two concurrent tasks both add to can pass the wiki group's 600-word check on each branch and
  fail it on the merge result (TSK-032 round 1: `wiki/pages/metamodel/types-and-records.md`, 606 words after
  merging with TSK-030's state categories).
- So `git merge-tree` being clean, or a text conflict being trivial, is not enough: run `scripts/check.sh` (at least
  `--group wiki`) in a detached worktree of the release branch with the task merged and any text conflict resolved.
- The fix is the worker's: merge the release branch into the task branch and shorten or move the added lines.
