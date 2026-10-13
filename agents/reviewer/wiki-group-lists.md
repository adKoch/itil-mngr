# Wiki lists that grow with each command group

Learned in TSK-043 review (2026-10-13).

- A task adding a command group or a storage area leaves these lists short unless it edits them; none of them is in
  a typical task's scope, so ADR-012 (correct a page made untrue, name it in the submission) is the way in:
  - `wiki/pages/cli/commands.md` "Layout": the parenthetical list of groups (`db`, ..., `scopes`).
  - `wiki/pages/storage/persisting/README.md`: one bullet per storage area with its `Database` methods.
  - `wiki/pages/cli/errors.md` "By command": the refusal messages of each command.
  - `wiki/pages/cli/README.md` "Commands" (see `cli-command-index.md`).
- `sqlite3` is not on the host path: to tamper with a stored row by hand use `nix shell nixpkgs#sqlite`, or rely on
  the kernel's `from_stored` tests.
