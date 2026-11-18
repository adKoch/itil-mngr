---
id: TSK-034
title: "Scopes as data"
status: completed
requirement: REQ-002
release: 0.2
branch: task/TSK-034-scopes
depends_on: [TSK-042]
scope: [crates/kernel/src/scopes.rs, crates/kernel/src/scopes/**, crates/kernel/src/lib.rs, crates/storage/src/scopes.rs, crates/storage/src/scopes/**, crates/storage/src/lib.rs, crates/storage/tests/scopes*.rs, crates/cli/src/cli.rs, crates/cli/src/commands.rs, crates/cli/src/commands/scopes/**, crates/cli/tests/scopes*.rs, wiki/pages/cli/setup/directory.md, wiki/pages/cli/setup/README.md, wiki/pages/storage/README.md, wiki/pages/metamodel/builtin-traits.md]
wiki:
  - wiki/pages/storage/README.md   # the 0005 tables made by TSK-042; the schema
  - wiki/pages/cli/errors.md   # the messages for a name in use or unknown
  - wiki/pages/metamodel/development.md   # ADR-011: the new events refuse unknown keys and read back
  - wiki/pages/architecture/README.md   # kernel, storage and cli placement
  - wiki/pages/testing/README.md   # temporary database files
rounds: { review: 2/3, defect: 0/3 }
approved_by: owner (chat, 2026-10-13 — REQ-002 "approved")
---
## Must read
[worker, reviewer]
- wiki/pages/cli/traits.md   # closest model: add/list/show of a managed library, its output, JSON and refusals
- wiki/pages/storage/persisting/README.md   # one immediate transaction per change, with its schema event
- wiki/pages/metamodel/record-edits.md   # how a record change is checked; TSK-032 adds the modes and the known-names input (its page builtin-traits.md exists after it)
- wiki/pages/cli/commands.md   # laying out a command group and its binary tests; `cli.rs` and `commands.rs` lines
[tester]
- wiki/pages/cli/traits.md   # output and exit codes of a managed library
- wiki/pages/cli/records.md   # what `record set` prints when a name is refused

## Goal
Scopes are data the tool manages, and a record can only be given a scope that exists (REQ-002 §2.1; enforcement by tokens is 0.3).

## Acceptance criteria
```gherkin
Scenario: Scopes are added and listed
  When `itil scope add checkout --name "Checkout platform"` and `itil scope list` run
  Then checkout is listed, also with --json, and is kept after reopening

Scenario: A key in use
  When a scope key is added twice
  Then it is refused naming it

Scenario: Only known scopes on records
  Given scope on
  When a record is given scope "chekout"
  Then it is refused naming the unknown scope (the check is the kernel's, TSK-032, fed by storage, TSK-042)

Scenario: Logged
  Then each added scope is a schema event in the log
```

## Constraints
- `cli.rs` and `commands.rs`: only this group's lines (ADR-012). The `cli/setup/` wiki folder is new: create its
  README if no other task has.
- Crate roots (`lib.rs`): only this task's own lines (ADR-012). Stored data refuses unknown keys and reads back
  what was written (ADR-011). Tests use temporary database files, never the default one.

## Out of scope
- Removing or renaming scopes; enforcement (0.3).

## Testing notes
- Kernel, storage and binary tests.

## Release notes
- `itil scope add|list`.

## Log
- 2026-10-13 Leader: created from REQ-002 (v0.2 plan).
- 2026-10-13 Leader: changed after the librarian's references batch @ 095c2c4 (scope, dependencies or criteria).
- 2026-10-13 Leader: dispatched (wave 3) after TSK-042.
- 2026-10-13 Leader: worker submission @ 66c6eb1. The move of wiki/pages/cli/types.md to cli/setup/types.md (cli/
  folder limit) is accepted: no open task references it. Wiki lines (worker):
  Wiki: must-read wiki/pages/cli/traits.md — a managed library prints the stored item as JSON for add and `{"<items>": [...]}` for list, and a refusal is exit code 1 naming the key; scope add/list follow that.
  Wiki: must-read wiki/pages/storage/persisting/README.md — every change appends its event in the same immediate transaction; a refusal rolls back so no row or event is left (tested for a duplicate key).
  Wiki: must-read wiki/pages/metamodel/record-edits.md — a `RecordEdit::Builtin(BuiltinEdit)` is checked by the kernel when the record changes; used it to test a scope that is not known.
  Wiki: must-read wiki/pages/cli/commands.md — a group is `commands/<group>/mod.rs` with `Args` and `run`, registered as a `Command` variant in cli.rs; binary tests use the Sandbox (via records_support) with a temporary database.
  Wiki: read wiki/pages/storage/builtin.md, wiki/pages/metamodel/builtin-traits.md, wiki/pages/storage/README.md, wiki/pages/cli/errors.md, wiki/pages/metamodel/development.md, wiki/pages/development/reviewing.md, wiki/guidelines.md
  Wiki: created wiki/pages/cli/setup/README.md, wiki/pages/cli/setup/directory.md
  Wiki: updated wiki/pages/storage/README.md, wiki/pages/metamodel/builtin-traits.md, wiki/pages/storage/builtin.md, wiki/pages/storage/persisting/README.md, wiki/pages/cli/README.md, wiki/pages/cli/commands.md, wiki/pages/cli/errors.md, wiki/pages/metamodel/writing-a-pack.md
  Wiki: updated wiki/pages/cli/types.md moved to wiki/pages/cli/setup/types.md (cli/ folder limit of 10 items)
- 2026-10-13 Leader: review round 1 — CHANGES REQUESTED: (blocking) moved cli/setup/types.md still says `README.md`
  for the cli README. Wiki lines (reviewer):
  Wiki: must-read wiki/pages/cli/traits.md — a refused input is `Failure::rejected`, exit code 1, one `error:` line; scope add follows that.
  Wiki: must-read wiki/pages/storage/persisting/README.md — a change and its event go in one immediate transaction and what is read is re-added through the kernel; `add_scope`/`read_scopes` do both.
  Wiki: must-read wiki/pages/metamodel/record-edits.md — `change_record` applies `RecordEdit::Builtin(BuiltinEdit)` and checks the record once; the scope tests use exactly that edit.
  Wiki: must-read wiki/pages/cli/commands.md — a group lives in `commands/<group>/mod.rs` with `Args` and `run`, registered as a `Command` variant in `cli.rs`; the scopes group matches.
  Wiki: read wiki/pages/development/reviewing.md, wiki/guidelines.md, wiki/pages/storage/builtin.md, wiki/pages/cli/setup/directory.md, wiki/pages/cli/setup/types.md
  Wiki: missing — guidance that moving a page to a subfolder changes the meaning of its bare `README.md`-style references (note written: /home/adam/projects/itil-mngr/agents/reviewer/wiki-page-move.md)
- 2026-10-13 Leader: worker resubmission @ 0fac550. Wiki lines (worker):
  Wiki: updated wiki/pages/cli/setup/types.md (its reference to cli/README.md), wiki/pages/storage/README.md (rewrap only)
- 2026-10-13 Leader: review round 2 — PASS. Wiki lines (reviewer):
  Wiki: must-read wiki/pages/cli/traits.md — a refused input is `Failure::rejected`, exit code 1, one `error:` line; scope add follows that.
  Wiki: must-read wiki/pages/storage/persisting/README.md — a change and its event go in one immediate transaction and what is read is re-added through the kernel; `add_scope` and `read_scopes` do both.
  Wiki: must-read wiki/pages/metamodel/record-edits.md — `change_record` applies `RecordEdit::Builtin(BuiltinEdit)` and checks the record once; the scope tests use that edit.
  Wiki: must-read wiki/pages/cli/commands.md — a group lives in `commands/<group>/mod.rs` with `Args` and `run`, registered as a `Command` variant in `cli.rs`; the scopes group matches.
  Wiki: read wiki/pages/development/reviewing.md (merge-tree and the merged-worktree check run), wiki/guidelines.md
  Wiki: missing — moving a page into a subfolder changes what its bare `README.md`-style references name (note: /home/adam/projects/itil-mngr/agents/reviewer/wiki-page-move.md)
- 2026-10-13 Leader: merged into release/0.2; `scripts/check.sh` all groups pass.
