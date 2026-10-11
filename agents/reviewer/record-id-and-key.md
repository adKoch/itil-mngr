# Record id and key (from the TSK-007 review, 2026-10-11)

- Since ADR-010 / TSK-007 a record has two names: `id` (opaque UUID v7, generated in storage) and `key`
  (`CHG-12`, derived by the kernel). The glossary (`wiki/pages/glossary/metamodel.md`) defines "prefix and key"
  but has no entry for the record id; a term entry would stop "id" and "key" being used as synonyms again
  (tests in TSK-004..006 asserted `record.id == "CHG-1"`).
- Branches cut before TSK-014 run a wiki check without the 120-character line limit, so `scripts/check.sh` passes
  there while the merge would fail. Reviewers check changed wiki pages with `awk 'length > 120'` by hand until
  such branches are rebased.
- In SQL migrations that re-create a table via `ALTER TABLE ... RENAME`, existing indexes keep their names and must
  be dropped before the new table re-creates them (0003 drops `events_by_record` first).
