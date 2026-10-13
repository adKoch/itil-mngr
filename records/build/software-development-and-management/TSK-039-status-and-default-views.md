---
id: TSK-039
title: "itil status and the default views"
status: submitted
requirement: REQ-002
release: 0.2
branch: task/TSK-039-status-and-default-views
depends_on: [TSK-038, TSK-035]
scope: [crates/cli/src/commands/status/**, crates/cli/pack/views/**, crates/cli/src/pack.rs, crates/cli/src/pack/**, crates/cli/src/commands/packs/**, crates/cli/tests/status*.rs, crates/cli/tests/pack*.rs, wiki/pages/cli/status.md, wiki/pages/cli/README.md, wiki/pages/metamodel/itil-pack.md]
wiki:
rounds: { review: 0/3, defect: 0/3 }
approved_by: owner (chat, 2026-10-13 — REQ-002 "approved")
---
## Must read

## Goal
`itil status` shows each person a configurable dashboard — their work, urgent and ongoing records — and the pack ships useful default views (REQ-002 §2.6).

## Acceptance criteria
```gherkin
Scenario: The dashboard
  Given a pack database with records assigned to adam, urgent incidents and changes being implemented
  When adam runs `itil status`
  Then it prints each view of the dashboard with its records; `--json` gives one object per view

Scenario: Default views
  Then a new pack database has the views mine, my group's queue, urgent, in flight, coming up, stale, overdue,
    recent, watching and known errors, and the dashboard lists them

Scenario: Configurable
  When the dashboard is changed to show only mine and urgent (`itil status --set mine,urgent` or a setting)
  Then `itil status` shows only those

Scenario: Views travel in packs
  Then `itil pack export` includes views and `pack import` adds them
```

## Constraints
- "Urgent" means priority <= 2 or impact 1 (owner: priority 1 is highest). `cli.rs`/`commands.rs`: own lines.
- Crate roots (`lib.rs`): only this task's own lines (ADR-012). Stored data refuses unknown keys and reads back
  what was written (ADR-011). Tests use temporary database files, never the default one.

## Out of scope
- Notifications, a feed of changes.

## Testing notes
- Binary tests on pack databases.

## Release notes
- `itil status` shows your work and what is urgent or in flight.

## Log
- 2026-10-13 Leader: created from REQ-002 (v0.2 plan).
