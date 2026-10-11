# Check groups: `--locked` hides later steps (TSK-001 review, 2026-10-11)

- `scripts/lib/common.sh` runs with `set -euo pipefail`, so a check group stops at its first failing command.
- `cargo clippy --locked` fails with "cannot update the lock file" as soon as a `Cargo.toml` changes a dependency
  without `Cargo.lock`. Any check placed after it in the `lint` group (the kernel dependency check) never runs then.
  A check that must name the cause has to run before the `--locked` cargo steps.
- To try a "temporary edit" scenario without touching tracked files: `git archive HEAD | tar -x -C
  agents/reviewer/tmp-task/copy`, `git init` + commit there (the flake needs a git tree), edit, run the group.

## For the librarian (outside TSK-001's scope)
- `wiki/pages/README.md` line 12 and `wiki/guidelines.md` line 22 still name `development/python.md`; it is now
  `development/rust.md`.
- `CLAUDE.md` still says "TSK-001 switches these to cargo".
