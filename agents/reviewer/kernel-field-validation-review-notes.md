# Kernel field validation: review notes (TSK-002 review, 2026-10-11)

- `jiff = "0.2"` with default features turns on `tz-system`, `tzdb-zoneinfo`, `tzdb-bundle-platform` (system time
  zone and zoneinfo file reads). The kernel only parses `Timestamp`s; `default-features = false, features = ["std"]`
  is enough and keeps IO-capable code out of the kernel. `cargo tree -p kernel -e features -i jiff` shows it.
- `jiff::Timestamp` parsing is more lenient than RFC 3339: it accepts a space separator (`2026-11-02 10:00Z`) and
  RFC 9557 annotations (`...Z[Europe/Paris]`); it refuses a datetime without offset.
- Probe pattern: a throwaway crate in `agents/reviewer/tmp-task/probe` with its own `[workspace]` and a path
  dependency on `crates/kernel`, run with `nix develop <worktree> --command cargo run --offline`, exercises kernel
  functions without touching tracked files.

## For the librarian (outside TSK-002's scope)
- `wiki/pages/architecture/README.md` still says "Today the crates are empty shells"; after TSK-002 the kernel holds
  field kinds and validation (and TSK-004 fills storage).

## Round 1 (2026-10-11)
- The `wiki` check group does not enforce a line width: wiki/pages/metamodel/README.md lines 33-34 reach 137 and 152
  characters while the rest of the wiki wraps at 120. If 120 is meant as a rule, `wiki/guidelines.md` and the check
  should say so.
