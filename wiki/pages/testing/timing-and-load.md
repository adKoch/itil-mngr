---
covers: [crates/storage/tests/trait_restore.rs, crates/cli/tests/records_list_and_history.rs, crates/acceptance/tests/cli_v02_indexes.rs]
reviewed: 2026-11-18
---
# Concurrency, timing and load tests

Split from `README.md` (layers and check groups). These tests can pass once and still be flaky, so they follow the
practice below.

## Concurrency tests
A test with threads or processes can pass once and still be flaky: a thread test of the storage failed 25 of 30
runs on its own while the check group passed. Before trusting one, run it in a loop, for example
`for i in $(seq 30); do cargo test -q -p storage --test <file> <name> || break; done`, and keep it inside the budget.

## Timing tests
A test of how time grows compares two sizes, not a time against a fixed limit. Debug builds under the full check are
noisy: a 6-times bound where linear growth gives 5 failed about 1 run in 30. Leave twice the expected ratio, take the
fastest of a few runs and let the sizes take turns (`crates/storage/tests/trait_restore.rs`, TSK-026).

## Load
- A test that needs many records writes them through `rusqlite` in one transaction (the binary would take minutes to
  create 20,000), and sets `updated_at` the same way to make a record stale; the binary reads the real clock.
- A guard against a slow command takes the fastest of three runs and allows either a fixed second or twenty times
  the same command on no records, whichever is larger, so a busy machine does not fail it
  (`records_list_and_history.rs`, 1,000 records, TSK-036).
- A test prints its times only when it fails: to read them, copy it into a throwaway worktree with the assertion
  replaced by `false`, and stop a load loop by its PID (`../development/reviewing-probes.md`).
