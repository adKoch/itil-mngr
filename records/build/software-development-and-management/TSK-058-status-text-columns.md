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
  - wiki/pages/metamodel/itil-pack/reservations.md   # the reservation fields (resource, holder, start, end) and the reserved view
  - wiki/pages/cli/find/views.md   # view commands and record list --view, which must print as before
  - wiki/pages/cli/commands.md   # context.now(), ITIL_NOW and how a command group and its binary tests are laid out
  - wiki/pages/testing/README.md   # binary tests on a temporary database
  - wiki/pages/storage/query/README.md   # the Query a view holds, if the text choice sits beside it
rounds: { review: 0/3, defect: 0/3 }
approved_by: owner (chat, 2026-11-18 — REQ-003 "Approved")
---
## Must read
[worker, reviewer]
- wiki/pages/cli/find/status.md   # closest model: the status text rows (`record_rows`), the default views and the reserved view
- wiki/pages/storage/query/views.md   # the stored View (serde, deny_unknown_fields): a new key must read old rows back
- wiki/pages/metamodel/development.md   # ADR-011: unknown keys and write/read symmetry for a changed stored shape
- wiki/pages/cli/find/view-files.md   # the view file form the pack views use, if a view names its columns there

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
