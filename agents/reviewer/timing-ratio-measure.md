# Seeing a timing test's real ratio (TSK-031 review)
- A timing test prints its times only when it fails. In the temporary review worktree, copy the test file to
  `tests/<name>_zz_measure.rs` with the assertion replaced by `false`, run it with a name filter, and grep
  "took" to read the measured times; the worktree is removed afterwards, so nothing is left behind.
- A `while true; do cargo test --workspace; done &` load loop leaves `cargo test` and a test binary running after
  `kill $LOOP`: list them with `ps -eo pid,ppid,cmd | grep <worktree>` and stop them by PID.
- Field names have no character check (kernel): a query reading `json_extract(fields, '$."name"')` breaks or reads
  a nested key when a name holds `"`. Worth probing wherever a field name ends up in a JSON path.
