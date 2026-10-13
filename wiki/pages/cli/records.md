---
covers: [crates/cli/src/commands/records/**]
reviewed: 2026-10-12
---
# Record commands

`itil record create <type> --title T [--description D] [--tag X] [--set name=value]... | show <record> |
set <record> [--title T] [--description D] [--tag X]... [--untag X]... [--set name=value]... [--clear name]... |
move <record> <state> | list [--type] [--state] [--trait] | history <record>`; the module is
`crates/cli/src/commands/records/`.

- A record is named by its key (`CHG-1`) or its id (ADR-010); an unknown one is refused by name.
- `--set` reads the value by the field's kind (`values.rs`): number (whole numbers stay whole), bool (`true` or
  `false`), a list as comma separated items read by the item kind, everything else (text, enum, datetime,
  references) as text. An unreadable value is `Failure::rejected`, listing every one. A name no field has is passed
  on as text so the kernel refuses it as unknown. The kernel checks everything else.
- **create** prints the key; JSON is `{"id", "key", "record"}`. **set** and **move** print `CHG-1 updated` or
  `CHG-1 moved to <state>` and the same JSON. A refused change lists every problem (exit code 1) and saves nothing.
  **create** and **set** refuse an empty or blank `--title` or `--tag` (`title: is required`, `tag: is required`;
  the kernel's check).
- **set** (options in `change/input.rs`) takes 1 to 100 changes of any option (`MAX_CHANGES`) and saves them as
  one change through `change_record`: title, description, tags added, tags removed, `--set` in order, then
  `--clear`, checked once on the record they leave, so a pair valid only together passes.
  `--description ""` removes the description. When a value cannot be read, the kernel still checks the
  readable edits (`Schema::change_record`, nothing saved) and the refusal lists both kinds of problem.
  Every refusal of a set has the heading `the changes cannot be made` (the `--json` `error`), whether a value was
  unreadable or only the kernel refused (`SET_REFUSED`). A field given to both `--set` and `--clear`, or a tag
  to both `--tag` and `--untag`, is refused before the database is opened, naming it: the second would silently
  undo the first.
  Clearing a field the type does not have is refused by the kernel. A set that changes no value prints
  `CHG-1 unchanged` and logs no event.
- **list** and **history** are in `find/list.md`.

Tests: `crates/cli/tests/records*.rs`; `records_support.rs` seeds traits and types through the storage crate.
The 1,000-record listing test takes the fastest of three runs and allows a second, or twenty times a listing of
no records when the machine is loaded, so it guards the speed without failing on a busy machine.
