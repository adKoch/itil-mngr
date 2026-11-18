---
covers: [crates/cli/src/cli.rs, crates/cli/src/commands.rs, crates/cli/src/context.rs, crates/cli/src/report.rs, crates/cli/src/failure.rs, crates/cli/tests/support/**]
reviewed: 2026-11-18
---
# Adding commands

## Layout
Each group lives in `crates/cli/src/commands/<group>/mod.rs` (`db`, `traits`, `types`, `records`, `links`,
`packs`, `scopes`, `users`, `groups`, `builtin`, `indexes`, `views`, `status`, `reservations`) with an `Args` type (a
clap `Args` struct) and `run(args, &Context) -> Result<(), Failure>`. `reservations` is the exception: three
top-level commands (`reserve`, `release`, `extend`), so it exports an `Args` type and a function per command
(`reservations.md`). `src/cli.rs` registers the group as a variant of
`Command` with its one-line `--help` text; a task builds its group by changing only its own module and, for
the binary tests, `crates/cli/tests/<group>*.rs`. A group's own `use` line in `cli.rs`
(`use crate::commands::scopes;`) keeps concurrent tasks off the shared one (ADR-012).

## Writing a command
1. Take what you need from the `Context`: `context.open_database()` returns the path and the `Database`;
   `context.now()` gives the time (RFC 3339) to pass to storage; the kernel never reads the clock;
   `context.local_now()` gives the time and local zone a typed time (`+2h`) is read at (`records/typed-times.md`);
   `context.time_writer()` writes a time in text output for people (`records/times-for-people.md`);
   `context.me(&database)` gives who runs the command, or `None` (`setup/me.md`).
2. Build a type that implements `Report` (`human()` text and `json()` value), and give it to `context.print`. Print
   nothing else on stdout, so `--json` stays one object.
3. Return storage's errors with `?`; `Failure` converts them, `ViewsError` too (a kernel refusal of a view is
   `Rejected` with its text, a storage failure stays `Refused`; one mapping for `view`, `status`, `pack` and a new
   pack database, TSK-048). `failure.rs` also holds `HOW_TO_SET_ME`, the hint every command gives when me is
   needed and not set (`setup/me.md`). Input a command refuses before storage (a bad value,
   an unreadable file) is `Failure::rejected(message, problems)`: exit code 1, one `error:` line per problem, and
   in JSON the message and the list. Add a `Failure` case only for a new exit code; it is shared by all groups.
4. A word from a fixed list the kernel owns (a built-in trait, a mode) is read by a clap `value_parser` function
   over the kernel's `named`, so an unknown word is a usage error (exit code 2) listing the allowed ones
   (`commands/builtin/`). Options several commands share are one `Args` struct put in with `#[command(flatten)]`
   (`records/builtin_options.rs`).
5. Lists that grow with each command or storage area, and that no task's scope names (correct them under
   ADR-012 and say so in the submission): the group list above; `README.md` "Commands" (every subcommand);
   `errors/README.md` (or a page of `errors/`) with the refusal messages; `../storage/persisting/README.md` (a bullet
   per
   storage area).

## Testing
- Binary tests use `tests/support/mod.rs`: `Sandbox::new().itil()` runs the binary with `HOME` in a temporary folder
  and `ITIL_DB` and `XDG_DATA_HOME` unset, and `TZ=UTC0`; pass `--db` with `sandbox.path("name.db")`.
- Check stdout, stderr and the exit code of each scenario. Unit tests of a type go in its `tests.rs` child module.
- Tests never touch the default database path (`../testing/README.md`).
