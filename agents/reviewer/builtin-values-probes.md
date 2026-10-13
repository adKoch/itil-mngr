# Probing built-in values (scope, assignment, due) from the CLI

Learned in TSK-033 review (2026-10-13).

- `itil builtin list|set <trait> <mode>`; `db init` (pack) has assignment and due on, scope off; `--empty` all off.
- `--scope` only succeeds once scopes exist (TSK-034): `itil builtin set scope on`, then
  `itil scope add <key> --name <Name>` (the `--name` is required), then `record create|set --scope <key>`.
- The trial check of `record set` (an unreadable `--set` beside a built-in option) counts the given scope/user/group
  names as known: an unknown scope is named only once every value can be read. By design (records.md).
- A 0.1 database (copy `tmp-task/tsk042-old-backup.db`): its types still have the `assignment` trait, so
  `--set assignee=…` sets the field there and `--assignee` sets the built-in value.
- Merging two tasks that each add a command group: the shared `use crate::commands::{...}` line in `cli.rs`
  conflicts. TSK-034 put its group on its own `use` line (ADR-012, `cli/commands.md`); rustfmt then wants the
  single-name `use` lines sorted (`builtin` before `scopes`), or the lint group fails on the merge.
- Function length: count every touched product function, not only the new ones. In TSK-033 `read_edits`
  (records/change.rs) grew from 18 to 22 lines with no exception comment, and round 1 missed it. A quick check:
  awk from each `fn` line to the closing brace at the same indent.
