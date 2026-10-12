# Timing tests: loop them inside the full check run, not only alone

- TSK-026 `restore_time_grows_in_proportion_to_the_records` (fastest of 3 restores, 5,000 under 6x 1,000) passed
  20/20 alone and 8/8 in `scripts/check.sh --group test`, but failed the first full `scripts/check.sh` run on the
  merged tree: 56 ms vs 404 ms, 7.2x. Linear is 5x, so a 6x bound leaves only ~20% for noise in a debug build.
- A loop of the single test binary is not enough evidence; a one-off spike in the full run still fails the gate.
- Logs of the run: `agents/reviewer/tmp-task/tsk026-*.log`.
- Round 2 (d5700b9): bound 10x (twice linear), sizes take turns, fastest of 3. Passed 3/3 full checks, 6/6 test
  group runs, 25/25 runs while `cargo test --workspace` looped in parallel. Load test: run the loop with a background
  workspace test loop and stop it (and its children) by PID afterwards; a test binary can outlive `kill` of the loop.
