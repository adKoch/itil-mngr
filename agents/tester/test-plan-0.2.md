# Test plan 0.2 (REQ-002), final testing @ d102e77

Parts, ordered by risk. Checkpoint after each group.

1. (CP1) Full suite `scripts/check.sh` (lint, test, wiki), each group within 300 s.
2. (CP1) TSK-048 regression, newly written `cli_v02_final.rs`: one set-me hint across db info / record list --view /
   status; status rows equal list rows; a bad view key in a pack import named once, nothing written.
3. (CP1) Scope review of tests: overlapping 0.2 tests compared; stale assertion message in cli_record_set_m3.rs fixed.
4. (CP2) Re-run of milestone acceptance (cli_v02_*): 0.1 database migration, modes/values, filters, views, status,
   pack views, indexes (20,000-record timing), related.
5. (CP2) Manual probe with the built binary on a scratch database: init, scope/user/group, record with all values,
   view add, status, pack export/import round trip.
