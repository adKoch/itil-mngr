---
id: TSK-054
title: "Pack: resource and reservation types and the reserved view"
status: submitted
requirement: REQ-003
release: 0.3
branch: task/TSK-054-reservation-pack
depends_on: [TSK-049]
scope: [crates/cli/pack/**, crates/cli/src/pack.rs, crates/cli/src/pack/**, crates/cli/tests/pack*.rs, crates/cli/tests/status_dashboard.rs, wiki/pages/metamodel/itil-pack*.md, wiki/pages/cli/find/status.md]
wiki:
rounds: { review: 0/3, defect: 0/3 }
approved_by: owner (chat, 2026-11-18 — REQ-003 "Approved")
---
## Must read

## Goal
New databases get a `resource` type (RES: name, kind, description), a `reservation` type (RSV: resource, holder,
start, end — both required — and purpose) whose trait has an exclusive window on resource, and a default view
"reserved" on the dashboard listing reservations open now or starting within 24 h (REQ-003 §2.3, §2.6).

## Acceptance criteria
```gherkin
Scenario: The types
  Given a new database
  Then `itil type list` shows resource (RES) and reservation (RSV), and `itil trait show` the reservation rule

Scenario: Start and end required
  When a reservation is created without an end
  Then it is refused naming end

Scenario: Overlap refused
  Given RSV-1 for RES-1 from now to +2h
  When RSV-2 is created for RES-1 from +1h to +3h
  Then it is refused as a conflict naming RSV-1

Scenario: Reserved on the dashboard
  Given a reservation open now, one starting in 3 h, one ended an hour ago and one starting in 2 days
  Then `itil status` shows the view reserved with the first two, each with resource, holder, start and end

Scenario: Pack export
  Then `pack export` carries the two types, their traits and the view, and a second import is unchanged
```

## Constraints
- The reservation workflow has at least an open state and done and cancelled ones (release = done).
- Existing databases are not changed; they get the types through `pack import`.

## Out of scope
- The reserve, release and extend commands (TSK-055). Exit code 3 (TSK-053).

## Testing notes
- Binary tests on a new temporary database.

## Release notes
- New databases have resource and reservation types and a "reserved" view in `itil status`.

## Log
