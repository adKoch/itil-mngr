---
covers: [crates/acceptance/tests/v03_support/**, crates/acceptance/tests/cli_v03_*.rs, crates/acceptance/tests/kernel_v03_*.rs]
reviewed: 2026-11-18
---
# Acceptance tests of release 0.3

Split from `acceptance.md` (helpers and the 0.1 layers); see `acceptance-0-2.md` for the 0.2 helpers this builds on.
Files: `cli_v03_windows.rs` (overlap, states, moves, exit code 3, concurrent writers), `cli_v03_rule_files.rs` (the
exclusive rule in trait files, traits stored by older releases), `cli_v03_times.rs` (typed times in `--set`,
`--where`, `--due`), `cli_v03_pack.rs` (the pack's resource and reservation types, the `reserved` view),
`cli_v03_lint.rs` (the function-length lint on sample files), and `kernel_v03_time_input.rs` (typed times and
lengths through the kernel's public functions). Helper: `v03_support/` (re-exports the 0.2 `Itil` and `Run`).

## Fixing the time
- Fix now with `ITIL_NOW=<exact time>` (`2026-11-18T09:15:00Z`) and the zone with `TZ` set to a POSIX rule, not a
  zone name: `v03_support::WARSAW` is `CET-1CEST,M3.5.0,M10.5.0/3`. A rule needs no zoneinfo files, so the test gives
  the same answer on NixOS and elsewhere (`../cli/records/typed-times.md`).
- `ITIL_NOW` moves only the reading of typed times. Created and updated times, and the `reserved` view, run on the
  clock: build windows for those relative to the real time (`date -u -d '-1 hour' +%Y-%m-%dT%H:%M:%SZ`).
- Windows built from the clock, one per record, that are meant to touch can overlap by microseconds; give touching
  windows an exact time, or loop the file 15 times before trusting it.
- `cli_v03_lint.rs` runs `python3`, which is on `PATH` inside `nix develop` only.
