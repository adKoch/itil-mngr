# Scope versus keeping the wiki true (from TSK-009 review, 2026-10-11)

- TSK-009 built `itil db info`, which made a line on `wiki/pages/architecture/README.md` untrue; that page was not in
  the task's `scope`, so the worker had to choose between the scope rule and the reviewer's "what the change makes
  untrue in the wiki is corrected".
- Suggestion: when a task changes what an adapter does, the Leader adds `wiki/pages/architecture/README.md` (or the
  page that summarises the adapter) to `scope`, or the wiki guidelines say that correcting one stale line elsewhere
  is allowed and named in the submission.
- Branches cut before TSK-014 still hold the old table form of the architecture page; an edit there conflicts with
  release/0.1 and can exceed 120 characters. Check `git merge-tree --write-tree release/0.1 <commit>` in review.
- Again in TSK-011: `wiki/pages/cli/README.md` (Commands) still says `type` prints "not built yet"; scope held only
  the page's index line. Each group task (TSK-010 to TSK-013) makes one more word of that line untrue.
