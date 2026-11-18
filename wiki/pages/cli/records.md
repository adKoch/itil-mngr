---
covers: [crates/cli/src/commands/records/**]
reviewed: 2026-10-13
---
# Record commands

`itil record create <type> --title T [--description D] [--tag X] [BUILT-IN] [--set name=value]... |
show <record> | set <record> [--title T] [--description D] [--tag X]... [--untag X]... [BUILT-IN]
[--set name=value]... [--clear name]... | move <record> <state> | list [--type] [--state] [--trait] [FILTER]... |
history <record> | related <record>`, where BUILT-IN is `[--scope S] [--assignee U] [--group G] [--due TIME]`;
the module is `crates/cli/src/commands/records/`.

- A record is named by its key (`CHG-1`) or its id (ADR-010); an unknown one is refused by name.
- `--set` reads the value by the field's kind (`values.rs`): number (whole numbers stay whole), bool (`true` or
  `false`), a list as comma separated items read by the item kind, everything else (text, enum, datetime,
  references) as text. An unreadable value is `Failure::rejected`, listing every one. A name no field has is passed
  on as text so the kernel refuses it as unknown. The kernel checks everything else.
- Built-in values (`../metamodel/builtin-traits.md`, TSK-033): `--scope`, `--assignee`, `--group` and `--due`
  (`builtin_options.rs`) give them as text; the kernel refuses one whose trait is off (`scope: cannot be set while
  the built-in trait scope is off`, exit code 1, nothing saved) and checks the rest. `--set` and `--clear` with
  `scope`, `assignee`, `assignment_group` or `due` reach the built-in value when the type has no field of that name
  (`values.rs`; Leader, 2026-10-13), so a 0.1 database whose types have the `assignment` trait keeps its fields.
  **show** prints each value held as `assignee: adam` after the description; JSON has them under
  `record.builtin`, left out when none is held.
- **create** prints the key; JSON is `{"id", "key", "record"}`. **set** and **move** print `CHG-1 updated` or
  `CHG-1 moved to <state>` and the same JSON. A refused change lists every problem (exit code 1) and saves nothing.
  **create** and **set** refuse an empty or blank `--title` or `--tag` (`title: is required`, `tag: is required`;
  the kernel's check).
- **set** (options in `change/input.rs`) takes 1 to 100 changes of any option (`MAX_CHANGES`) and saves them as
  one change through `change_record`: title, description, tags added, tags removed, the built-in options, `--set`
  in order, then `--clear`, checked once on the record they leave, so a pair valid only together passes.
  `--description ""` removes the description. When a value cannot be read, the kernel still checks the
  readable edits (`Schema::change_record`, nothing saved) and the refusal lists both kinds of problem. That check
  has the stored modes but not the known scopes, users and groups, which storage keeps to itself: the names given
  count as known there, and an unknown one is named once the values can be read (`change.rs`).
  Every refusal of a set has the heading `the changes cannot be made` (the `--json` `error`), whether a value was
  unreadable or only the kernel refused (`SET_REFUSED`). A name given to two of `--set`, its built-in option and
  `--clear` (create: the first two), or a tag to `--tag` and `--untag`, is refused before the database is opened,
  naming it: one would silently undo the other.
  Clearing a field the type does not have is refused by the kernel. A set that changes no value prints
  `CHG-1 unchanged` and logs no event.
- **list** (its filters, sort and limit) in `find/list.md`, **history** in `find/history.md`,
  **related** in `find/related.md`.

Tests: `crates/cli/tests/records*.rs`; `records_support.rs` seeds traits and types through the storage crate.
The 1,000-record listing test takes the fastest of three runs and allows a second, or twenty times a listing of
no records when the machine is loaded, so it guards the speed without failing on a busy machine.
