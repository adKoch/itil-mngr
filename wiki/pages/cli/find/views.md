---
covers: [crates/cli/src/commands/views/**, crates/cli/tests/views*.rs]
reviewed: 2026-11-18
---
# View commands

`itil view list|show|add|remove` manage saved views, and `itil record list --view <key>` runs one (REQ-002 §2.6,
TSK-038). The kernel checks a view (`../../storage/query/views.md`); the commands read files, call storage and print.

## View files
TOML, or JSON when the file name ends in `.json`; the keys are the stored view's (`key`, `name`, `description`,
`query`, `columns`). `record list --view` prints `key  state  title` whatever columns the view names; only
`itil status` shows them (`status.md`). Unknown keys are refused at any depth (ADR-011). Examples, and the times
and groups relative to the runner: `view-files.md`.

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
  is `failure.rs`'s `HOW_TO_SET_ME` (`../commands.md`).
- An unknown view is `there is no view "x"`; a query the types refuse since it was added is the kernel's refusal
  (`no type queried has a field "x"`), exit code 1.

## Tests
`crates/cli/tests/views.rs` and `views_relative.rs`, on the four-record database of `records_filters_support.rs`;
the view files are written in their own temporary folder. It holds the pack's default views (`status.md`), so
test views take other keys. The binary reads the clock, so `views_relative.rs` writes record times relative to
when it runs; the kernel tests give the time.
