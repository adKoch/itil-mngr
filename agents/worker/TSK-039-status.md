# TSK-039 status (worker)

- Done and committed on task/TSK-039-status-and-default-views: nine default views (crates/cli/pack/views/), added
  by create_database; `itil status` (all views in order added; skipped without me; refused noted; JSON per view);
  tests/status.rs, pack tests; wiki cli/find/status.md, pack.md, itil-pack.md, find/README.md.
- Blocked (Exception, round 2): (1) storing the dashboard setting needs crates/storage/src/settings.rs and
  crates/cli/src/commands/db/settings.rs (exhaustive match on Setting); (2) crates/cli/tests/views.rs and
  views_relative.rs fail: pack databases now hold the default views (key in use; `view list` != "no views").
- Next once scope is widened: `Setting::Dashboard` (view keys, space-separated), `itil status set <view>...`,
  dashboard_views() reads it (unknown/removed key -> note); fix the two views test files; scenario 3 test.
