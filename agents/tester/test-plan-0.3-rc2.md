# Test plan 0.3 rc.2 (REQ-003 with §6), tester, release/0.3 @ caefcd9

1. Times for people (TSK-059/060/061): kernel write/read, DST round trip, repeated autumn hour, show/history/status in
   local and UTC, JSON unchanged, paste back, conflict/extend/release messages. Tests: kernel_v03_time_display,
   cli_v03_people_times. Checkpoint 1.
2. Scope review of the 0.3 tests written before times printed for people: cli_v03_status (list --view row),
   cli_v03_reserve (taken message). Done: both tightened (no deletion).
3. Conflicts, concurrency, reservations, pack, rule files (unchanged parts): cli_v03_windows, cli_v03_reserve,
   cli_v03_pack, cli_v03_rule_files; the acceptance crate repeated 3 times. Checkpoint 2.
4. `scripts/check.sh` (lint, test, wiki).
