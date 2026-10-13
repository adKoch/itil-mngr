---
id: TSK-044
title: "Me: who runs the command"
status: submitted
requirement: REQ-002
release: 0.2
branch: task/TSK-044-me
depends_on: [TSK-042]
scope: [crates/storage/src/settings.rs, crates/storage/src/settings/**, crates/storage/src/lib.rs, crates/storage/tests/settings*.rs, crates/cli/src/context.rs, crates/cli/src/commands/db/**, crates/cli/tests/db*.rs, wiki/pages/cli/README.md, wiki/pages/cli/commands.md, wiki/pages/storage/README.md]
wiki:
rounds: { review: 0/3, defect: 0/3 }
approved_by: owner (chat, 2026-10-13 — REQ-002 "approved")
---
## Must read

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
