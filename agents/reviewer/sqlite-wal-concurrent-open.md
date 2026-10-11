# SQLite: switching to WAL on a new file while another process opens it (TSK-004 review, 2026-10-11)

- `PRAGMA journal_mode = WAL` returns SQLITE_BUSY ("database is locked") at once when another connection has the
  same file open in rollback mode; the busy timeout is not used for it (seen in ~0.3 ms).
- Two processes opening one new file failed in 19 of 40 runs; 8 processes on an already-WAL file: 0 of 10.
- Consequence for storage: setting WAL needs its own retry (or a check that the file is already WAL first), apart
  from `busy_timeout`.
- Testing: a concurrency test that passes once in `scripts/check.sh` can still be flaky. Run it in a loop
  (`for i in $(seq 30); do cargo test -q -p storage --test <file> <name>; done`) before trusting it; the TSK-004
  thread test failed 25 of 30 runs on its own.
- Candidate wiki homes: `wiki/pages/storage/` (the rule how WAL is set) and `wiki/pages/testing/` (loop
  concurrency tests). Also `wiki/pages/architecture/README.md` still says "the crates are empty shells".
- Fix in TSK-004 round 1 (c4fc5f8): `enable_write_ahead_log` retries the pragma on SQLITE_BUSY every 5 ms up to the
  30 s busy deadline. After it: 2 processes 0/40 failures, 8 processes 0/15; the looped thread test 0/10, ~10 s.
