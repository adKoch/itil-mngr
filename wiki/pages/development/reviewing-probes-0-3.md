---
covers: [crates/cli/src/commands/reservations/**, crates/storage/src/exclusive/**, scripts/lib/check_function_length.py]
reviewed: 2026-11-30
---
# Probes of release 0.3 reviews

Reviewer notes of 0.3, folded in here. It is description; `reviewing.md` and `reviewing-probes.md` have the others.

## Windows and trait rules
- A pack file with `[[traits]]` + `[traits.exclusive]` is the quickest way to try a trait key by hand: `pack import`,
  `pack export f.toml`, `pack import` into a fresh `--db` (the second says `unchanged`). `trait add` reads the CLI's
  own `TraitFile`, so a new `Trait` key reaches it only when that file is extended.
- Try an empty (start == end) and an inverted window, a touching one, another offset (`13:30+02:00`), a cancelled
  record reopened with `record move`, and a key change with `record set`. A refused creation takes no number.
- The pack's `reservation` trait owns `resource`, `start`, `end`, `holder`; a probe trait needs other names (field
  names are unique across traits). With the real pack: `record create resource --title DB-3`, then two overlapping
  `record create reservation --set resource=RES-1 ...`: exit 3.
- A reader shared by two commands (`read_trait_file` for `trait add` and `trait edit`) makes a key legal in both:
  probe `edit` with a file that adds the new key (it must be refused or applied, never accepted and dropped).

## Time input
- `"…T09:00[America/New_York]"` parses as `jiff::civil::DateTime` and drops the zone annotation, so a fall back
  from `Timestamp` reads it as local time. `civil::Time` reads `"14"` as 14:00. jiff spans read `"1 day ago"`.
- Kernel functions without touching the worktree: copy the worktree into the scratchpad (without `target/`), add a
  `#[test]` that `eprintln!`s to the module's `tests.rs`, run it with `--nocapture`.
- A refusal path of `record set` must return before `change_record` (a bad `--due` saves nothing). When the CLI
  starts reading a value itself, grep `../cli/errors/` for the kernel message it can no longer reach.
- `records::Args` sits at clippy's `large_enum_variant` limit in `cli.rs`; a new field trips it until boxed.

- Fix the reading time and zone with `ITIL_NOW=2026-11-18T09:15:00Z` and `TZ=CET-1CEST,M3.5.0,M10.5.0/3`; an unknown
  `TZ` falls back to `/etc/localtime`.

## Reservations, packs and views
- `--holder ""` is accepted (a blank holder), though a blank me counts as unset. Release is two writes (set `end`,
  then move); a release of a cancelled or done window is refused.
- Pack against an older database: a real 0.2 binary is in the nix store (`ls -d /nix/store/*itil-0.2.0`); `db init`
  with it, then `pack import` of the new export: only new items may say `added`; a changed default view or trait
  is a conflict and refuses the whole import. A `record_reference` accepts a key no record has (not the pack's rule).
- A pack workflow test that checks a chain assumes `cancelled` is last; try the edges of a type without it by hand.
- A view file's `columns`: mixed forms work; probe 5000 entries (refused over 10).

## The function-length lint
- Compare a parser-based lint with an independent count from rustfmt layout (the `fn` line to the first line of its
  indentation plus `}`). The baseline matches by file and name, so count by hand a listed function that grew.
- A task branch cut before the lint passes it; the merge result may not. Run the lint in a detached worktree.
- `.claude/rules/clean-code.md` covers `scripts/**/*.py` (200-line soft limit), but no check counts `.py` lines:
  run `wc -l scripts/lib/*.py`.
