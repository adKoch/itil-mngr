---
covers: [crates/kernel/src/builtin/old_assignment.rs, crates/kernel/src/builtin/old_assignment/**]
reviewed: 2026-11-18
---
# The old assignment trait of 0.1

Split from `README.md` (the built-in traits).
0.1's pack gave every type a base trait `assignment` (`assignee`, `assignment_group`; `../itil-pack/README.md`). Turning
the built-in assignment on or enforced moves its values to the built-in values and removes the trait (TSK-035;
`builtin/old_assignment.rs`):
- `old_assignment_removal(library, catalog)` gives the `TraitRemoval` (the trait as stored, the types using it, their
  `required_on` rules), or `None` without a base trait keyed `assignment` whose fields are all assignment value
  names. A custom trait of that key, a user's or the old one brought back by `trait restore` (which restores as
  custom), is left alone (Leader, 2026-10-13, TSK-035 review). The library plans removals of custom traits only, so
  it plans with a custom copy; the trait stays base in the log.
- `moving_events_of(records, rules, at)` gives each record's `BuiltinChanged` events, checked as given values
  against the rules with the new mode. A blank old value is no value and does not move. Any refusal refuses the
  whole move: `AssignmentMoveRefused` lists every record's problems, one line, `INC-1 assignee: "bob" is not a known
  user; …`.
