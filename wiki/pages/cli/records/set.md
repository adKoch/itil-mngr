---
covers: [crates/cli/src/commands/records/**]
reviewed: 2026-11-18
---
# record set

Split from `README.md` (the record commands).

- **set** (options in `change/input.rs`) takes 1 to 100 changes of any option (`MAX_CHANGES`) and saves them as
  one change through `change_record`: title, description, tags added, tags removed, the built-in options, `--set`
  in order, then `--clear`, checked once on the record they leave, so a pair valid only together passes.
  `--description ""` removes the description. When a value cannot be read (a `--set` value, or a `--due` time,
  listed first; `typed-times.md`), the kernel still checks the
  readable edits (`Schema::change_record`, nothing saved) and the refusal lists both kinds of problem. That check
  has the stored modes but not the known scopes, users and groups, which storage keeps to itself: the names given
  count as known there, and an unknown one is named once the values can be read (`change.rs`).
  Every refusal of a set has the heading `the changes cannot be made` (the `--json` `error`), whether a value was
  unreadable or only the kernel refused (`SET_REFUSED`). A name given to two of `--set`, its built-in option and
  `--clear` (create: the first two), or a tag to `--tag` and `--untag`, is refused before the database is opened,
  naming it: one would silently undo the other.
  Clearing a field the type does not have is refused by the kernel. A set that changes no value prints
  `CHG-1 unchanged` and logs no event.
