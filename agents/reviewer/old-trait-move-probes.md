# Probing the 0.1 assignment move (`builtin set assignment on`)

Learned in TSK-035 review (2026-10-13).

- A real v0.1.0 database: in 0.1, `record create <type> --title T --set assignee=bob --set "assignment_group= "`
  is accepted (unknown user, blank group), so a real file holds values the 0.2 checks refuse. 0.1 has no `user`
  command.
- Probes on the new binary: `enforced` with unknown names (exit 1, modes stay off, history unchanged); `on`
  (values move, `type show` no longer lists the trait); off and on again (nothing more); `trait restore assignment
  --yes` (comes back custom, record has both the field and the built-in value); `--json` refusal (one string).
- Not the old trait, but matched: a custom trait keyed `assignment` with an `assignee` field, added with
  `trait add` to a new database. `builtin set assignment off` then `on` removed it without asking.
- A new file under `crates/kernel/src/builtin/` needs a `mod` line in `crates/kernel/src/builtin.rs`, which a scope
  glob `builtin/**` does not cover.
- Function length: count from the `fn` line to the closing brace (as for `read_edits` in TSK-033).
- A real v0.1.0 file stores the pack trait as base (`trait list` shows `(base)`); a restore brings it back custom.
  Re-run the real-file trial whenever the matching rule changes, even if the worker says the move path did not.
