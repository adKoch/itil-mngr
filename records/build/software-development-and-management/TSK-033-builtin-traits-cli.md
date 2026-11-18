---
id: TSK-033
title: "CLI: built-in traits and their values on records"
status: completed
requirement: REQ-002
release: 0.2
branch: task/TSK-033-builtin-traits-cli
depends_on: [TSK-030, TSK-042]
scope: [crates/cli/src/commands/db/**, crates/cli/tests/db*.rs, crates/cli/pack/types/*.toml, crates/cli/pack/traits/assignment.toml, crates/acceptance/tests/**, crates/cli/src/cli.rs, crates/cli/src/commands.rs, crates/cli/src/commands/builtin/**, crates/cli/src/commands/records/**, crates/cli/src/pack.rs, crates/cli/src/pack/**, crates/cli/tests/builtin*.rs, crates/cli/tests/records*.rs, crates/cli/tests/pack*.rs, wiki/pages/cli/README.md, wiki/pages/cli/commands.md, wiki/pages/cli/setup/builtin.md, wiki/pages/cli/setup/README.md, wiki/pages/cli/records.md, wiki/pages/cli/pack.md, wiki/pages/metamodel/itil-pack.md]
wiki:
  - wiki/pages/cli/README.md   # global options, db init, errors and exit codes
  - wiki/pages/cli/errors.md   # the messages to refuse a value while a trait is off
  - wiki/pages/storage/README.md   # where the modes and columns of TSK-032 live
  - wiki/pages/architecture/README.md   # the CLI never validates; the kernel decides
  - wiki/pages/testing/acceptance.md   # the 0.1 acceptance tests that a changed pack default may break
rounds: { review: 3/3, defect: 0/3 }
approved_by: owner (chat, 2026-10-13 — REQ-002 "approved")
---
## Must read

[worker, reviewer]
- wiki/pages/cli/records.md   # closest model: `--set` reading, create, set and show, to gain --scope/--assignee/--group/--due
- wiki/pages/cli/commands.md   # laying out a new command group and its binary tests; `cli.rs` and `commands.rs` lines
- wiki/pages/cli/pack.md   # how a new file gets the pack and `db init --empty`: the defaults to change
- wiki/pages/metamodel/itil-pack.md   # the pack's `assignment` trait and the types that use it

[tester]
- wiki/pages/cli/records.md   # what create, set and show print, exit codes and `--json`
- wiki/pages/cli/pack.md   # what `db init` and `db init --empty` create

## Goal
From the command line a database turns built-in traits off, on or enforced, and records get and show their scope, assignee, group and due date (REQ-002 §2.1).

## Acceptance criteria
```gherkin
Scenario: Modes from the command line
  When `itil builtin list` runs, then `itil builtin set assignment on`
  Then the list shows each built-in trait with its mode, and the change is kept

Scenario: Values on records
  Given assignment and due on
  When `itil record create incident --title X --assignee adam --group dba --due 2026-11-01T12:00Z` runs
  Then `record show` and `--json` show them, and `record set --assignee/--group/--due/--scope` changes them, logged

Scenario: Off is refused
  When `--scope` is given while scope is off
  Then exit code 1 naming scope

Scenario: New databases
  When a new database is created with the pack
  Then assignment and due are on and scope is off; `db init --empty` has all three off
```

## Constraints
- Leader decision within REQ-002: new pack databases turn assignment and due on, and the pack types no longer use the
  old `assignment` trait (the built-in replaces it; field names stay unique, ADR-005); scope starts off.
- `cli.rs` and `commands.rs`: only this group's lines.
- Leader decisions: `--set assignee=…`, `--set assignment_group=…` and `--set due=…` keep working as another way to
  set the built-in values, so 0.1 scripts and the importer need no change. Acceptance tests may change only where a
  0.1 fact changed (the pack no longer has the `assignment` trait).
- Crate roots (`lib.rs`): only this task's own lines (ADR-012). Stored data refuses unknown keys and reads back
  what was written (ADR-011). Tests use temporary database files, never the default one.

## Out of scope
- Scopes, users, groups as data (TSK-034); moving 0.1 assignment values (TSK-035).

## Testing notes
- Binary tests on temporary files.

## Release notes
- `itil builtin` and `--scope/--assignee/--group/--due` on records.

## Log
- 2026-10-13 Leader: created from REQ-002 (v0.2 plan).
- 2026-10-13 Leader: changed after the librarian's references batch @ 095c2c4 (scope, dependencies or criteria).
- 2026-10-13 Leader: dispatched (wave 3) after TSK-042.
- 2026-10-13 Leader: worker submission @ ebcb6d9. Accepted outside scope: crates/cli/tests/types_edit.rs and
  importers/markdown-records/tests/lenient.rs (only where the pack lost `assignment`); wiki moves and fixes under
  ADR-012. TSK-034 made the same cli/types.md → cli/setup/types.md move and its own cli/setup/README.md; whichever
  merges second resolves. Wiki lines (worker):
  Wiki: must-read wiki/pages/cli/records.md — `record set` checks every edit once; when a value can't be read, the kernel still checks the readable edits (the TSK-042 note fixed in change.rs)
  Wiki: must-read wiki/pages/cli/commands.md — a group is `commands/<group>/mod.rs` with `Args` and `run`, registered as one `Command` variant in cli.rs (only my lines added)
  Wiki: must-read wiki/pages/cli/pack.md — `create_database` fills a draft file and publishes it with a hard link, so the modes are set in the draft
  Wiki: must-read wiki/pages/metamodel/itil-pack.md — every pack type listed `assignment`; all six were changed and the page rewritten
  Wiki: read wiki/pages/metamodel/builtin-traits.md, wiki/pages/storage/builtin.md, wiki/pages/cli/errors.md, wiki/pages/development/reviewing.md, wiki/guidelines.md
  Wiki: created wiki/pages/cli/setup/README.md, wiki/pages/cli/setup/builtin.md
  Wiki: updated wiki/pages/cli/README.md, wiki/pages/cli/commands.md, wiki/pages/cli/errors.md, wiki/pages/cli/pack.md, wiki/pages/cli/records.md, wiki/pages/metamodel/itil-pack.md
  Wiki: updated (outside scope, ADR-012) wiki/pages/metamodel/README.md, wiki/pages/metamodel/type-example.md, wiki/pages/metamodel/writing-a-pack.md, wiki/pages/metamodel/types-and-records.md; moved wiki/pages/cli/types.md → wiki/pages/cli/setup/types.md
  Wiki: missing a public storage call for the built-in rules (known scopes, users, groups), so the CLI's trial check can name unknown names
- 2026-10-13 Leader: review round 1 — CHANGES REQUESTED: (blocking) a 37-line test function. Leader decisions: finding
  2 — a built-in value given both by its option and by `--set` is refused, like `--set` with `--clear`; the merge
  with TSK-034 is resolved in this round as the reviewer laid out; the scope binary test is added after the merge.
  Wiki lines (reviewer):
  Wiki: must-read wiki/pages/cli/records.md — `record set` refuses a name given to both `--set` and `--clear` before opening the database, because the second would silently undo the first; this is the basis for suggestion 2
  Wiki: must-read wiki/pages/cli/commands.md — a group is `commands/<group>/mod.rs` with `Args` and `run`, registered as one `Command` variant in `cli.rs`; after TSK-034, with its own `use` line (ADR-012)
  Wiki: must-read wiki/pages/cli/pack.md — `create_database` builds a draft file and publishes it with a hard link, so modes set in the draft appear whole or not at all
  Wiki: must-read wiki/pages/metamodel/itil-pack.md — every pack type listed the `assignment` trait (`assignee`, `assignment_group`); checked that all six types and the page dropped it
  Wiki: read wiki/pages/development/reviewing.md, wiki/pages/metamodel/builtin-traits.md, wiki/pages/cli/errors.md, wiki/pages/cli/setup/directory.md (TSK-034)
  Wiki: also used agents/reviewer/old-release-database.md, agents/reviewer/merge-wiki-word-limit.md, agents/reviewer/wiki-page-move.md
  Wiki: missing the rule that a test function also has a 30-line hard ceiling is not on any wiki page (reviewing.md mentions only the file-size gap of the lint group)
- 2026-10-13 Leader: worker resubmission @ b94431f (merged release/0.2 with TSK-034, TSK-043, TSK-031). Wiki lines (worker):
  Wiki: must-read wiki/pages/cli/records.md — `--set` with `--clear` is refused because "the second would silently undo the first"; I applied the same rule to an option with `--set`
  Wiki: must-read wiki/pages/cli/commands.md — each group has its own `use` line in cli.rs (TSK-034's convention), which I used to resolve the cli.rs merge
  Wiki: must-read wiki/pages/cli/pack.md — not used this round
  Wiki: must-read wiki/pages/metamodel/itil-pack.md — not used this round
  Wiki: read wiki/pages/cli/setup/directory.md (the `scope add` and `user add` forms used in the new tests)
  Wiki: updated wiki/pages/cli/README.md, wiki/pages/cli/commands.md, wiki/pages/cli/records.md, wiki/pages/cli/setup/README.md, wiki/pages/cli/setup/builtin.md
  Wiki: updated (outside scope, ADR-012) wiki/pages/cli/errors.md, wiki/pages/cli/setup/directory.md
- 2026-10-13 Leader: review round 2 — CHANGES REQUESTED: (blocking) `read_edits` 22 lines without an exception
  comment. Everything else confirmed, incl. the merge resolutions. Wiki lines (reviewer):
  Wiki: must-read wiki/pages/cli/records.md — a name given to two of `--set`, its built-in option and `--clear` is refused before the database opens; checked on create and set
  Wiki: must-read wiki/pages/cli/commands.md — each group has its own `use` line in `cli.rs` (ADR-012); the merged cli.rs keeps it for `builtin`
  Wiki: must-read wiki/pages/cli/pack.md — `create_database` builds a draft and publishes it whole, so the modes come with the new file
  Wiki: must-read wiki/pages/metamodel/itil-pack.md — no pack type uses `assignment` any more; the built-in replaces it
  Wiki: read wiki/pages/development/reviewing.md, wiki/pages/cli/setup/directory.md, wiki/pages/cli/errors.md, wiki/pages/cli/setup/README.md
  Wiki: missing no wiki page says that touched product functions must be checked against the 20-line limit by hand (the lint group checks only file size)
- 2026-10-13 Leader: worker resubmission @ 8031cb9 (fix 8d2af39). Wiki lines (worker):
  Wiki: must-read wiki/pages/cli/records.md — `record set` applies base edits, then `--set`, then `--clear`, in that order; `edits_in_order` keeps that order
  Wiki: read wiki/pages/development/reviewing.md (rule 11: the lint group checks file length only, so I checked function length by hand)
  Wiki: missing a check of function length; reviewing.md covers file length only, and this finding repeated across two rounds
- 2026-10-13 Leader: review round 3 — PASS. Wiki lines (reviewer):
  Wiki: must-read wiki/pages/cli/records.md — `record set` builds its edits in the order title, description, tags, built-in options, `--set`, `--clear`; `edits_in_order` keeps that order
  Wiki: must-read wiki/pages/cli/commands.md — each command group lives in `commands/<group>/` and has its own `use` line in cli.rs; unchanged in this round
  Wiki: must-read wiki/pages/cli/pack.md — a new pack database gets its modes in the draft file; checked again with `builtin list` on a fresh `db init`
  Wiki: must-read wiki/pages/metamodel/itil-pack.md — the pack types no longer use `assignment`; unchanged in this round
  Wiki: read wiki/pages/development/reviewing.md
- 2026-10-13 Leader: merged into release/0.2; `scripts/check.sh` all groups pass.
