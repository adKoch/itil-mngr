# Assigning pages to tasks
- Closest model first: the page of the finished work the task copies (storage task: storage/README.md; kernel
  trait/type task: the matching metamodel/* page; CLI task: the domain page it presents).
- Add architecture/README.md for any task that places code across kernel, storage and cli (dependency rules).
- metamodel/development.md carries ADR-011 rules 2 and 3 (unknown keys, write/read symmetry): assign it to tasks
  that read files into kernel types or add a check on one path.
- Max 4 pages per role counts shared plus own group; keep the shared group at 4 and the [tester] group at 2.
- guidelines.md is outside pages/, so it cannot be listed; name it in a reason instead.
- Do not run python3 directly (not on PATH); use scripts/check.sh. perl -0pi works for record edits.

## Usage after M3 (TSK-017 to TSK-027)
- Most read: storage/persisting (now a folder: README, records, removal), metamodel/types-and-records, fields-and-traits,
  metamodel/development, development/rust, cli/records, cli/traits, cli/packs, cli/commands.
- Not read in these tasks: architecture/README, glossary, metamodel/relations, metamodel/itil-pack, cli/pack. Assign
  architecture only when code is placed across crates; itil-pack only to tasks that change the pack files.
- After a split, `wiki:` of unstarted tasks must name the new page (storage/persisting/records.md or removal.md).
- Reviewer notes cannot be rewritten by the librarian: moving a note means deleting it, so keep process tips in
  wiki/pages/development/reviewing.md.
- Pages not re-checked against code in the M3 batch (only stamped by commits): cli/records, cli/traits, cli/types,
  development/rust, development/wiki, metamodel/development, testing/README (tester edits it on test/M3).

## Release review 0.1
- "May be stale" flags after M3 came only from `crates/**` covers matching the acceptance tests; the code was unchanged.
- Testing now has `testing/acceptance.md` (split from README); metamodel has `type-example.md` (split from
  types-and-records). Unstarted tasks that named the old sections should name these.

## covers: (TSK-wiki-A, 0.2)
- `covers:` names only the code a page describes; never `crates/**`, `crates/<crate>/**` or `importers/**`. Only
  `testing/acceptance.md` covers `crates/acceptance/**`, so acceptance commits flag one page.
- When a new page is written, list its own module paths, not the crate.

## Release start 0.2
- References batch for TSK-030..041 set. Pages near 600 words were split first: `metamodel/record-edits.md` (from
  types-and-records) and `cli/find/list.md` (from cli/records); the `cli/` folder had 9 items, so new "find and focus"
  pages belong in `cli/find/`.
- Process pages: `development/records.md` (IDs, task item, Log), `development/defects.md` (defects, checkpoints).
  Errors: `cli/errors.md`; pack authoring: `metamodel/writing-a-pack.md`.
- A task whose page does not exist yet: name the closest page in Must read and the future page in `scope`.

## References for TSK-032..045 (0.2, second batch)
- The wiki check refuses a path that does not exist, also in Must read: name the closest existing page and put the
  future page in the reason ("exists after TSK-nnn"). A kernel-only task gets no [tester] group.
- Check scopes against `crates/cli/src/commands/db/mod.rs` (`db init --empty`, `db info`), `crates/cli/pack/**` and
  `crates/acceptance/tests/` (they name the pack's assignment trait and the schema version).

## TSK-047 (0.2)
- Gap from TSK-039: no page says a query has no time relative to now or a groups-of-me test; TSK-047 writes it into storage/query.md (599 words: it must split) and views.md.

## Maintenance + release review 0.2
- Page paths now: types are `cli/setup/types.md`; find commands `cli/find/{list,history,related,views,view-files,status,refusals}.md`;
  storage `schema.md`, `query-sql.md`, `view-running.md`; state categories live in `metamodel/type-example.md`;
  process probes in `development/reviewing-probes.md`. `cli/records.md`, `traits.md`, `pack.md`, `packs.md` stay at `cli/`.
- Full folders: `metamodel/` (10), `storage/` (10). New pages there need a subfolder first.
- Pages still 570+ words: builtin-traits, fields-and-traits, packs, records, itil-pack, directory, errors, README(cli).
- Not re-checked against code this batch (stale list): importers/markdown-records, metamodel/fields-and-traits,
  testing/README.
- Reviewer notes were all removed; lasting parts are in `development/reviewing-probes.md`.

## Release start 0.3
- Pages moved by TSK-wiki-D/G/F: `storage/query/{README,sql,views,view-running}.md`; `metamodel/types/{README,record-edits,type-example}.md`;
  `metamodel/{fields-and-traits,builtin-traits,itil-pack}/` are folders (README plus removal.md, old-assignment.md,
  workflows.md); `cli/packs/{README,import,new-file}.md`, `cli/records/{README,set}.md`, `cli/errors/{README,records,find}.md`,
  `cli/setup/people.md`; `testing/{timing-and-load,old-databases,acceptance-0-2}.md`. `cli/` has 9 items: one free.
- The cli README has a command table (command, page, JSON): a new command adds a row.
- Task `scope:` lines that name moved pages go stale (TSK-053 `cli/errors.md`, TSK-054 `itil-pack*.md`): report, do not edit.
- wrap.pl in tmp-task (ignored) rewraps lines over 120; no python3 on PATH, use perl.

## Maintenance 0.3
- Usage (TSK-049..058): most read development/reviewing (20 mentions), metamodel/fields-and-traits/exclusive-windows,
  metamodel/development, development/reviewing-probes, metamodel/writing-a-pack, cli/commands, development/rust,
  cli/errors/records, cli/traits, cli/find/status, metamodel/time-input. Rarely read: storage/indexes, itil-pack/workflows.
- New pages: cli/reservations, cli/records/typed-times, testing/acceptance-0-3, development/reviewing-probes-0-3,
  glossary/reservations. Tasks on reservations get cli/reservations first; on time input, metamodel/time-input.
- Not re-checked against code (stamp is old, covers changed): cli/commands, cli/errors/find, cli/find/list, cli/find/status,
  cli/packs/README, cli/records/README, cli/setup/{indexes,me}, development/{defects,records,wiki}, importers/*,
  metamodel/types/type-example, storage/README, storage/persisting/removal, architecture/README.
- Reviewer notes are untracked files (git keeps nothing): the 0.3 ones were folded into reviewing-probes-0-3.md.

## References TSK-059..061 (0.3, rc.2 times for people)
- 059 time-input (page time-display.md is its future page); 060 status/typed-times/records README; 061 reservations/errors/records.
  Text time printers outside the three scopes: commands/records/related.rs (`shares name=value`, a datetime value prints
  stored), commands/records/change.rs and create.rs print no times. cli/find/status.md (579 words) will need a split if 060 grows it.

## Release 0.3.1 (maintenance + review)
- Release tasks (TSK-062..065) read `development/releasing.md`; its probes are in `development/reviewing-probes-release.md`.
- Reviewer notes are untracked files: removing them leaves no git change; fold them into a `reviewing-probes-*` page first.
- Stale flags after this release came from `groups.sh`/`flake.nix` commits only; the pages already told the facts.
