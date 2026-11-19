---
covers: [crates/acceptance/tests/v02_support/**, crates/acceptance/tests/cli_v02_*.rs, crates/acceptance/tests/fixtures/**]
reviewed: 2026-11-18
---
# Acceptance tests of release 0.2

Split from `acceptance.md` (helpers and the 0.1 layers). Files `cli_v02_*.rs` (builtin, builtin_upgrade, final, find,
indexes, status, types, views, views_time), helper `v02_support/`.

- A pack database by default, `ITIL_USER` removed from each child and set per call (`run_as`).
- `tests/fixtures/v01.db` is a real database made by the released 0.1.0 binary (schema 4, the old `assignment`
  trait; INC-1 adam/dba, CHG-1 bob, INC-2); copy it, never edit it (`old-databases.md`).
- Rows are inserted or backdated through `rusqlite` (20,000 records in one transaction; `updated_at` for stale and
  recent views), since the binary reads the clock (`timing-and-load.md`).
- Final (0.2): `cli_v02_final.rs`: TSK-048 shared-helper checks across commands (plan:
  `agents/tester/test-plan-0.2.md`).
