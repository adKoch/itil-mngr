---
id: TSK-018
title: "Lint: the 300-line file ceiling is checked"
status: submitted
requirement: REQ-001
release: 0.1
branch: task/TSK-018-file-size-check
depends_on: []
scope: [scripts/lib/*.py, scripts/lib/groups.sh, wiki/pages/development/rust.md, wiki/pages/development/README.md]
wiki:
rounds: { review: 0/3, defect: 0/3 }
approved_by: owner (chat, 2026-10-11 — M3 plan "ok"; rule from owner 2026-10-11 "no, split it")
---
## Must read

## Goal
A source file over the hard ceiling of 300 lines fails the lint group, so it is caught before review (found in the
DEF-001 review: an acceptance test file of 319 lines passed every check; ADR-008).

## Acceptance criteria
```gherkin
Scenario: A long file fails the lint group
  Given a Rust file under crates/ or importers/ with 301 lines
  When `scripts/check.sh --group lint` runs
  Then it fails naming the file and its line count

Scenario: Files at the ceiling pass
  Given every Rust file has at most 300 lines
  Then the lint group passes

Scenario: The project passes today
  When `scripts/check.sh` runs on the release branch
  Then all groups pass
```

## Constraints
- No exception goes above 300 lines (owner, 2026-10-11: "no, split it"). The lint group stays within its budget.

## Out of scope
- The soft limits (20 lines per function, 200 per file) stay a review matter.

## Testing notes
- Run the check on a temporary copy with a long file.

## Release notes
- The lint group fails a source file over 300 lines.

## Log
- 2026-10-11 Leader: created from the DEF-001 review (finding 1).
