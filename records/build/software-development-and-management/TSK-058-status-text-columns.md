---
id: TSK-058
title: "itil status: the reserved view shows resource, holder and window as text"
status: submitted
requirement: REQ-003
release: 0.3
branch: task/TSK-058-status-text-columns
depends_on: [TSK-054]
scope: []   # set by the Leader after the librarian's references batch
wiki:
rounds: { review: 0/3, defect: 0/3 }
approved_by: owner (chat, 2026-11-18 — REQ-003 "Approved")
---
## Must read

## Goal
In the plain-text `itil status`, the "reserved" view shows each reservation's resource, holder, start and end, so a
reservation nobody released is visible at a glance, not only in `--json` (REQ-003 §2.6, owner answer 4).

## Acceptance criteria
```gherkin
Scenario: Reservations as text
  Given RSV-1 for RES-1 held by alice from 10:00 to 12:00 today, and it is 11:00
  When `itil status` runs
  Then the reserved view's row for RSV-1 shows RES-1, alice, and its start and end

Scenario: Other views unchanged
  Then every other default view prints its rows as in 0.2, and `--json` is unchanged
```

## Constraints
- A general way for a view to choose what its text rows show is preferred to a special case for reservations,
  if it stays within one worker session; otherwise raise an Exception with the options.
- A view stored before reads back and runs as before (ADR-011). Tests use temporary database files.

## Out of scope
- Changing the JSON of `status` or `record list`.

## Testing notes
- Binary tests on a new temporary database, with the time fixed by `ITIL_NOW` (TSK-052).

## Release notes
- `itil status` shows each reservation's resource, holder and window.

## Log
- 2026-11-18 Leader: created from the TSK-054 Exception (plain-text status rows are `key state title`, outside its
  scope). Needs a references batch before dispatch.
