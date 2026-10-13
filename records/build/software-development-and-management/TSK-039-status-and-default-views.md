---
id: TSK-039
title: "itil status and the default views"
status: submitted
requirement: REQ-002
release: 0.2
branch: task/TSK-039-status-and-default-views
depends_on: [TSK-038, TSK-035]
scope: [crates/cli/src/cli.rs, crates/cli/src/commands.rs, crates/cli/src/commands/status/**, crates/cli/pack/views/**, crates/cli/src/pack.rs, crates/cli/src/pack/**, crates/cli/tests/status*.rs, crates/cli/tests/pack.rs, wiki/pages/cli/find/status.md, wiki/pages/cli/find/README.md, wiki/pages/cli/pack.md, wiki/pages/metamodel/itil-pack.md]
wiki:
rounds: { review: 0/3, defect: 0/3 }
approved_by: owner (chat, 2026-10-13 — REQ-002 "approved")
---
## Must read

## Goal
`itil status` shows each person a configurable dashboard — their work, urgent and ongoing records — and new pack databases ship useful default views (REQ-002 §2.6).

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
  When the dashboard is set to mine and urgent
  Then `itil status` shows only those; the setting is kept

Scenario: Empty and unknown
  When a view in the dashboard has no records, or me is not set
  Then it says so instead of failing; views that need me are skipped with a note
```

## Constraints
- "Urgent" = priority <= 2 or impact 1, open by category (owner: priority 1 is highest). `cli.rs`/`commands.rs`:
  only this group's lines.
- Crate roots (`lib.rs`): only this task's own lines (ADR-012). Stored data refuses unknown keys and reads back
  what was written (ADR-011). Tests use temporary database files, never the default one.

## Out of scope
- Views in pack export and import (TSK-045); notifications, a feed.

## Testing notes
- Binary tests on pack databases.

## Release notes
- `itil status` shows your work and what is urgent or in flight.

## Log
- 2026-10-13 Leader: created from REQ-002 (v0.2 plan).
