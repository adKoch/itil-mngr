# Storage: several edits, no-op edits, listing (TSK-017 review, 2026-10-11)

- `change_fields` / `change_field` log nothing for an edit that leaves a value as it was (clearing an empty field,
  setting the current value). The record is still checked and rewritten, so a no-op on a record that is invalid
  under today's rules is still refused. Through the CLI, `itil record set CHG-1 --clear <empty field>` still prints
  `CHG-1 updated` and `history` shows no event; TSK-020 decides what the CLI prints for it.
- Clearing a name the type does not have is refused (`UnknownField`), even if the record holds it. That cannot strand
  a record today: `edit_trait` refuses removing or renaming a field (`FieldRemovedOrRenamed`) and `remove_trait`
  clears the values first.
- A refused creation takes no number (the transaction rolls back), so a numbering gap in tests comes from the public
  `take_next_number`.
- To check that a task branch merges into the moved release branch: `git merge-tree --write-tree release/<x.y> <ref>`
  (prints only a tree id when clean), then a detached worktree of the release branch with
  `git merge --no-commit --no-ff <ref>` to run `scripts/check.sh` on the merged result; remove with
  `git worktree remove --force`.
