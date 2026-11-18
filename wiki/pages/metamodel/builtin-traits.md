---
covers: [crates/kernel/src/builtin.rs, crates/kernel/src/builtin/**, crates/kernel/src/records/base_rules.rs]
reviewed: 2026-10-13
---
# Built-in traits (built in the kernel)

REQ-002 §2.1. Three traits whose logic is code, not data: **scope**, **assignment** and **due**. They are not in the
trait library and no type lists them: when one is on, it applies to every record of every type (ADR-006; Leader,
2026-10-13). Storage keeps the modes and values (TSK-042), the CLI sets them (TSK-033).

## Modes
`BuiltinMode` is `off`, `on` or `enforced`; `BuiltinModes` holds one per `BuiltinTrait` and defaults to all off, so a
0.1 database behaves as before. `BuiltinModes::change_of(trait, mode, at)` gives a `BuiltinModeChanged` schema event
(`None` when the trait has that mode) and `apply` replays it. Scope cannot be enforced yet: that means tokens limited
to scopes, which come with the server in 0.3 (`BuiltinError::ModeNotAvailable`). For due, enforced is the same as on.

## Values
A record's `builtin: BuiltinValues` holds `scope`, `assignee`, `assignment_group` and `due` (a time), each a text
or none. They are base values, not fields: `Schema::problems` and the field checks never see them, a move keeps
them, and their names are not in `RESERVED_FIELD_NAMES`, so a 0.1 database whose `assignment` trait has an `assignee`
field still loads. Record JSON leaves `builtin` out when it holds none, and a record without it reads as holding none.

A `BuiltinValue` names one value; `BuiltinValue::named` maps `scope`, `assignee`, `assignment_group` and `due` to it,
so a caller can let `--set assignee=…` set the built-in value (Leader, 2026-10-13; TSK-033). Changes: a
`RecordEdit::Builtin(BuiltinEdit)` gives a `BuiltinChanged` event (`record-edits.md`); `NewRecord::with_builtin`
gives values on create.

## Checks
`Schema::with_builtin_rules(BuiltinRules)` gives the modes and the `KnownNames` (scopes, users, groups) that storage
reads; a schema without them has every trait off. The known scopes are the keys of the kernel's `Scopes`, added with
`itil scope add`; the known users and groups are those of `People`, added with `itil user|group add`
(`../cli/setup/directory.md`). Only values given in `create` or an edit are checked, never the
ones a record holds, so a record that got a value while its trait was on can still be changed, and clearing is never
refused. A given value is refused, named by its value name:
- its trait is off: `Reason::BuiltinOff` (`scope: cannot be set while the built-in trait scope is off`);
- it is blank: `Reason::Required`; a due that is no time as datetime fields take it: `Reason::WrongKind`;
- a scope not among the known scopes, whenever scope is on: `Reason::NotKnown` (`"x" is not a known scope`);
- with assignment enforced only, an assignee or group not among the known users or groups (`Reason::NotKnown`).

## The old assignment trait of 0.1
0.1's pack gave every type a base trait `assignment` (`assignee`, `assignment_group`; `itil-pack.md`). Turning the
built-in assignment on or enforced moves its values to the built-in values and removes the trait (TSK-035;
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
