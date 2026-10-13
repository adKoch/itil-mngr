---
covers: [crates/cli/src/commands/views/**, crates/cli/tests/views*.rs]
reviewed: 2026-10-13
---
# View commands

`itil view list|show|add|remove` manage saved views, and `itil record list --view <key>` runs one (REQ-002 §2.6,
TSK-038). The kernel checks a view (`../../storage/views.md`); the commands read files, call storage and print.

## View files
TOML, or JSON when the file name ends in `.json`; the keys are the stored view's: `key`, `name`, optional
`description`, and `query` in the form of `kernel::Query` (`../../storage/query.md`). Unknown keys are refused at
any depth (ADR-011), and so is an unknown category (serde names the ones there are). A query too large to run
(over 100 conditions …) is refused when added, naming the view and the bound (`../../storage/views.md`).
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
Relative to when the view runs and who runs it (TSK-047; forms in `../../storage/views.md`):
```toml
{ on = "updated", test = { ge = { now = "-24h" } } }               # recent
{ on = { builtin = "due" }, test = { lt = { now = "0s" } } }       # overdue
{ on = { field = "planned_start" }, test = { lt = { now = "7d" } } }
{ on = { builtin = "assignment_group" }, test = "my_groups" }      # my groups' queue
```

## Output
| Command | Human | `--json` |
|---|---|---|
| `list` | `key  name` per view, in the order added, or `no views` | `{"views": [view]}` |
| `show <key>` | `view key  name`, the description if any, `query: <JSON>` | the view as stored |
| `add <file>` | like `show`, starting `added view` | the view as stored |
| `remove <key>` | `removed view key  name` | `{"removed": view}` |

`remove` asks no `--yes`: nothing but the view is lost, and the `view_removed` event holds it.

## record list --view
- The view's query runs as stored: `--view` cannot be given with any filter, sort or limit option (clap usage
  error, exit code 2); `VIEW_REPLACES` in `records/list.rs` lists them.
- `running.rs` gives the kernel `Running`: me from `context.me` (`ITIL_USER`, then the stored me), me's groups
  from the stored people, and `context.now()`. Me in no group (or unknown) lists nothing for `my_groups`.
- A view testing `me` or `my_groups` with nobody named is refused, exit code 1:
  `view "mine" compares with me, who is not set; set ITIL_USER or run `itil db set me <user>``. The text
  repeats `db/settings.rs`'s, which this task could not change.
- An unknown view is `there is no view "x"`; a query the types refuse since it was added is the kernel's refusal
  (`no type queried has a field "x"`), exit code 1.

## Tests
`crates/cli/tests/views.rs` and `views_relative.rs`, on the four-record database of `records_filters_support.rs`;
the view files are written in their own temporary folder. It holds the pack's default views (`status.md`), so
test views take other keys. The binary reads the clock, so `views_relative.rs` writes record times relative to
when it runs; the kernel tests give the time.
