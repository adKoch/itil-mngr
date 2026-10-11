# CLI group help text goes stale (TSK-013 review, 2026-10-11)
- `crates/cli/src/cli.rs` holds each group's one-line `--help` text, "(not built yet)" included. Group tasks
  (TSK-010 trait, TSK-013 link) scope only their own module, so the text stays "(not built yet)" after the group is
  built: `itil --help` showed `trait` and `link` as not built. Worth a scope line for cli.rs in group tasks, or a
  clean-up task.
- `crates/cli/src/failure/tests.rs` uses `itil link` as its example of `Failure::NotBuilt`; still valid as a unit
  test, but the example group is now built.
