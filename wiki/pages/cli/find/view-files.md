---
covers: [crates/cli/src/commands/views/file.rs, crates/cli/pack/views/*.toml]
reviewed: 2026-11-18
---
# View files

Split from `views.md` (the commands, their output and `record list --view`). What a view file may hold, with
examples; the kernel's checks are in `../../storage/query/views.md` and `../../storage/query/view-running.md`.

TOML, or JSON when the file name ends in `.json`; the keys are the stored view's: `key`, `name`, optional
`description`, `query` in the form of `kernel::Query` (`../../storage/query/README.md`), and optional `columns`:
values the text rows of `itil status` show (`status.md`), each an operand as a condition's `on` takes it
(`{ field = "holder" }`, `{ builtin = "assignee" }`, `"updated"`). In TOML, `columns` goes before `[query]`, or
it lands inside the query and is refused as an unknown key. At most 10 columns. The pack's `reserved` view:
`columns = [{ field = "resource" }, { field = "holder" }, { field = "start" }, { field = "end" }]`.
Unknown keys are refused at any depth (ADR-011), and so is an unknown category (serde names the ones there are).
A query too large to run (over 100 conditions …) is refused when added, naming the view and the bound
(`../../storage/query/view-running.md`).
```toml
key = "urgent"
name = "Urgent"

[query]
categories = ["active", "new"]
any_of = [[
    { on = { field = "priority" }, test = { le = 2 } },
    { on = { field = "impact" }, test = { eq = 1 } },
]]
sort = [{ by = { field = "priority" } }]
limit = 20
```
"Mine": `query = { conditions = [{ on = { builtin = "assignee" }, test = "me" }] }`. A TOML datetime must be
written as a quoted string; an unquoted one reaches the query as a table and is refused as the wrong kind.
Relative to when the view runs and who runs it (TSK-047; forms in `../../storage/query/view-running.md`):
```toml
{ on = "updated", test = { ge = { now = "-24h" } } }               # recent
{ on = { builtin = "due" }, test = { lt = { now = "0s" } } }       # overdue
{ on = { field = "planned_start" }, test = { lt = { now = "7d" } } }
{ on = { builtin = "assignment_group" }, test = "my_groups" }      # my groups' queue
```

