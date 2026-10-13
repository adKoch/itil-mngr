---
id: TSK-044
title: "Me: who runs the command"
status: working
requirement: REQ-002
release: 0.2
branch: task/TSK-044-me
depends_on: [TSK-033]
scope: [crates/cli/tests/support/mod.rs, crates/storage/src/settings.rs, crates/storage/src/settings/**, crates/storage/src/lib.rs, crates/storage/tests/settings*.rs, crates/cli/src/context.rs, crates/cli/src/commands/db/**, crates/cli/tests/db*.rs, wiki/pages/cli/README.md, wiki/pages/cli/commands.md, wiki/pages/storage/README.md]
wiki:
  - wiki/pages/cli/errors.md   # how a note or refusal is printed
  - wiki/pages/storage/persisting/README.md   # one immediate transaction per change
  - wiki/pages/testing/README.md   # tests set ITIL_USER on the child process, never on the test's own environment
  - wiki/pages/architecture/README.md   # settings are storage; reading the environment is the CLI's
rounds: { review: 0/3, defect: 0/3 }
approved_by: owner (chat, 2026-10-13 — REQ-002 "approved")
---
## Must read
[worker, reviewer]
- wiki/pages/cli/README.md   # closest model: `db info`, its text and JSON, global options and the Context
- wiki/pages/storage/README.md   # opening, the schema and the settings table made by TSK-042
- wiki/pages/cli/commands.md   # the Context, Report and Failure a command uses
[tester]
- wiki/pages/cli/README.md   # what `db info` prints and its JSON
- wiki/pages/cli/errors.md   # exit codes and the refusal texts

## Goal
The tool knows who runs a command — from `ITIL_USER` or a database setting — so views like "mine" work for whoever runs them (REQ-002 §2.5).

## Acceptance criteria
```gherkin
Scenario: Me from the environment
  Given ITIL_USER=adam
  When `itil db info` runs
  Then it names me as adam; --json too

Scenario: Me from the database
  When `itil db set me adam` runs
  Then later commands know me as adam; ITIL_USER wins when both are given

Scenario: Unknown me
  Given neither
  Then `db info` says me is not set and how to set it
```

## Constraints
- Settings live in the settings table from TSK-042.
- Crate roots (`lib.rs`): only this task's own lines (ADR-012). Stored data refuses unknown keys and reads back
  what was written (ADR-011). Tests use temporary database files, never the default one.

## Out of scope
- Views (TSK-038).

## Testing notes
- Storage and binary tests.

## Release notes
- `ITIL_USER` or `itil db set me` tell the tool who you are.

## Log
- 2026-10-13 Leader: created from REQ-002 (v0.2 plan).
- 2026-10-13 Leader: changed after the librarian's references batch @ 095c2c4 (scope, dependencies or criteria).
- 2026-10-13 Leader: dispatched (wave 4) after TSK-033.
- 2026-10-13 Leader: worker submission @ 1a27a8a. Decisions: "me" need not name a known user (accepted); before
  review, crates/cli/tests/support/mod.rs added to scope for one `env_remove("ITIL_USER")` in the Sandbox, so tests
  do not depend on the developer's environment. Wiki lines (worker):
  Wiki: must-read wiki/pages/cli/README.md — `db info` prints text and a JSON object; I kept the 0.1 JSON keys the same and added `me`
  Wiki: must-read wiki/pages/storage/README.md — schema 5 already has the settings table, so no migration was added
  Wiki: must-read wiki/pages/cli/commands.md — input refused before storage is `Failure::rejected` (exit 1); a word from a fixed list is read by a clap value_parser (exit 2)
  Wiki: also used wiki/pages/storage/builtin.md, wiki/pages/storage/persisting/README.md, wiki/pages/testing/README.md, wiki/pages/cli/setup/directory.md, wiki/pages/development/reviewing.md
  Wiki: created wiki/pages/cli/setup/me.md (`cli/` already holds 10 items, and cli/README.md and storage/README.md would have gone over 600 words)
  Wiki: updated wiki/pages/cli/README.md, wiki/pages/cli/commands.md, wiki/pages/storage/README.md, wiki/pages/cli/setup/README.md (index line for the new page, outside scope)
  Wiki: missing the `me cannot be blank` refusal in wiki/pages/cli/errors.md (outside scope)
- 2026-10-13 Leader: worker resubmission @ 191ab30 (df0958f: Sandbox clears ITIL_USER; errors.md line; merge of
  release/0.2 with TSK-033, TSK-037). Wiki lines as in the first submission, plus: updated wiki/pages/cli/errors.md
  (ADR-012, the `me cannot be blank` refusal).
