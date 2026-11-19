---
covers: [crates/acceptance/tests/v03_support/**, crates/acceptance/tests/cli_v03_*.rs, crates/acceptance/tests/kernel_v03_*.rs]
reviewed: 2026-11-18
---
# Acceptance tests of release 0.3

Split from `acceptance.md` (helpers and the 0.1 layers); see `acceptance-0-2.md` for the 0.2 helpers this builds on.
Files: `cli_v03_windows.rs` (overlap, states, moves, exit code 3, concurrent writers), `cli_v03_rule_files.rs` (the
exclusive rule in trait files, traits stored by older releases), `cli_v03_times.rs` (typed times in `--set`,
`--where`, `--due`), `cli_v03_pack.rs` (the pack's resource and reservation types, the `reserved` view),
`cli_v03_reserve.rs` (reserve, release, extend, races of three processes), `cli_v03_status.rs` (the `reserved`
view in plain `status`), `cli_v03_lint.rs` (the function-length lint on sample files), and
`kernel_v03_time_input.rs` (typed times and lengths through the kernel's public functions),
`kernel_v03_time_display.rs` (times written for people, read back, round trip over the change days),
`cli_v03_people_times.rs` (show, history, status, paste back, `--utc`, `ITIL_UTC=1`, JSON unchanged) and
`cli_v03_people_messages.rs` (conflict, extend and release messages).
Helper: `v03_support/` (re-exports the 0.2 `Itil` and `Run`; `cli(itil, env, "a|b c")` runs the binary in
Warsaw at the fixed now).

## Fixing the time
- Fix now with `ITIL_NOW=<exact time>` (`2026-11-18T09:15:00Z`) and the zone with `TZ` set to a POSIX rule, not a
  zone name: `v03_support::WARSAW` is `CET-1CEST,M3.5.0,M10.5.0/3`. A rule needs no zoneinfo files, so the test gives
  the same answer on NixOS and elsewhere (`../cli/records/typed-times.md`).
- `ITIL_NOW` moves only the reading of typed times. Created and updated times, and the `reserved` view, run on the
  clock: build windows for those relative to the real time (`date -u -d '-1 hour' +%Y-%m-%dT%H:%M:%SZ`).
- Tests of `release` (its "now" is the end it sets), of `extend` on a running window and of any view run the binary
  without `ITIL_NOW` (`live` in `cli_v03_reserve.rs`) and bound the result by two readings of the real
  clock, one before and one after the command
  (`stamp(-1)`, `stamp(1)`: seconds from the real clock). Never compare with a fixed time.
- Windows built from the clock, one per record, that are meant to touch can overlap by microseconds; give touching
  windows an exact time, or loop the file 15 times before trusting it.
- `cli_v03_lint.rs` runs `python3`, which is on `PATH` inside `nix develop` only.
- Since times print for people, a test that proves a text output lacks a stored RFC 3339 time proves nothing; compare
  with the exact people's form (`kernel::write_time`, `write_time_utc`) built from the `--json` value instead.
