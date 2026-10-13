---
id: TSK-040
title: "Records related by service, item or scope"
status: submitted
requirement: REQ-002
release: 0.2
branch: task/TSK-040-related-records
depends_on: [TSK-031, TSK-036]
scope: [crates/storage/src/query.rs, crates/storage/src/query/**, crates/storage/tests/related*.rs, crates/cli/src/commands/records/related.rs, crates/cli/src/commands/records/mod.rs, crates/cli/tests/records_related*.rs, wiki/pages/cli/records.md]
wiki:
rounds: { review: 0/3, defect: 0/3 }
approved_by: owner (chat, 2026-10-13 — REQ-002 "approved")
---
## Must read

## Goal
`itil record related <record>` lists open records that share its service, configuration item or scope, so the incident to link is found in one command (REQ-002 §2.7).

## Acceptance criteria
```gherkin
Scenario: Shared configuration item
  Given CHG-1 on pg-main-01 and open incidents INC-1, INC-2 on pg-main-01 and INC-3 on auth-01
  When `itil record related CHG-1` runs
  Then INC-1 and INC-2 are listed with what they share; INC-3 is not

Scenario: Only open, not already linked twice
  Then closed or cancelled records (by category) are left out, and records already linked are marked as linked

Scenario: JSON
  Then `--json` gives each record with the shared values
```

## Constraints
- The query runs in storage (TSK-031).
- Crate roots (`lib.rs`): only this task's own lines (ADR-012). Stored data refuses unknown keys and reads back
  what was written (ADR-011). Tests use temporary database files, never the default one.

## Out of scope
- Ranking or fuzzy matching.

## Testing notes
- Binary tests.

## Release notes
- `itil record related` finds records to link.

## Log
- 2026-10-13 Leader: created from REQ-002 (v0.2 plan).
