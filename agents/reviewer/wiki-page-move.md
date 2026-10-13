# Moving a wiki page into a subfolder

- When a page moves one folder down (TSK-034: `cli/types.md` to `cli/setup/types.md`), its bare references such as
  `` (`README.md`) `` silently change meaning: they now name the new folder's README. The wiki check passes because
  that file exists. Grep the moved page for every backticked `*.md` and check each still names the intended page.
- `cli/types.md` is now `cli/setup/types.md` (applies to `cli-command-index.md`).
