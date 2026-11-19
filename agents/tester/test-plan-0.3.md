# Test plan 0.3 (REQ-003), tester, release/0.3 @ e658aa6

Parts by risk; each checkpoint returns the defects so far.
1. Conflict correctness and concurrency (TSK-049/050/053/055): half-open overlap, open states only, reopen/move/extend
   checks, two-key rules, two writers (record create and `reserve`), looped. Tests: cli_v03_windows, cli_v03_reserve.
   Checkpoint 1.
2. Commands and the clock (TSK-051/052/055): reserve/release/extend exit codes 0/1/2/3, typed times in local time,
   DST day, unreadable input. Tests: kernel_v03_time_input, cli_v03_times, cli_v03_reserve.
3. Pack and status (TSK-054/058): types, required start/end, reserved view with expiry, plain status text, export and
   re-import unchanged. Tests: cli_v03_pack, cli_v03_reserve. Checkpoint 2.
4. Rule files, lint, regressions (TSK-056/057): cli_v03_rule_files, cli_v03_lint, `scripts/check.sh`, the whole
   acceptance crate repeated 3 times for flakiness.
