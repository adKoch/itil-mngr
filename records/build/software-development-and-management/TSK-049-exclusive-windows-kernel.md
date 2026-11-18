---
id: TSK-049
title: "Kernel: exclusive time windows declared on a trait"
status: working
requirement: REQ-003
release: 0.3
branch: task/TSK-049-exclusive-windows-kernel
depends_on: []
scope: [crates/kernel/src/traits.rs, crates/kernel/src/traits/**, crates/kernel/src/exclusive.rs, crates/kernel/src/exclusive/**, crates/kernel/src/lib.rs, wiki/pages/metamodel/**]
wiki:
  - wiki/pages/architecture/README.md   # the kernel does no IO and reads no clock; the caller gives it the other records
  - wiki/pages/metamodel/writing-a-pack.md   # the trait file form the rule is written in and exported to
  - wiki/pages/cli/traits.md   # `trait show` and `add` print the rule back
  - wiki/pages/metamodel/types/type-example.md   # the state categories new, active, waiting, done, cancelled
rounds: { review: 0/3, defect: 0/3 }
approved_by: owner (chat, 2026-11-18 — REQ-003 "Approved")
---
## Must read
[worker, reviewer]
- wiki/pages/metamodel/fields-and-traits/README.md   # closest model: the trait library, what add and edit refuse, a declared check beside the fields
- wiki/pages/metamodel/development.md   # ADR-011: a trait stored before reads back unchanged; a new rule goes in the write path, not `add_stored`
- wiki/pages/metamodel/types/README.md   # type catalog and state categories: which records are "new or active"

## Goal
A trait can declare that records sharing the value of its key field(s) must not have overlapping time windows (a
start and an end field of the trait) while in state category new or active, and the kernel can tell, for a record
and the other records given to it, which ones conflict (REQ-003 §2.1). The rule is general, not tied to reservations.

## Acceptance criteria
```gherkin
Scenario: A trait declares an exclusive window
  Given a trait file with fields resource, start and end and a rule "exclusive on resource, window start to end"
  When the trait is added
  Then it is accepted, and showing or exporting the trait gives the rule back

Scenario: A rule that cannot work is refused
  When the rule names a field the trait does not have, or a start or end that is not a datetime
  Then the trait is refused, naming the rule and the field

Scenario: Overlap is half-open
  Given a record for resource DB-3 from 10:00 to 12:00
  Then a record for DB-3 from 11:00 to 13:00 conflicts, one from 12:00 to 13:00 does not,
  and one for DB-4 from 11:00 to 13:00 does not

Scenario: Only open records count
  Given a record for DB-3 from 10:00 to 12:00 in a done or cancelled state
  Then a record for DB-3 from 11:00 to 13:00 does not conflict with it

Scenario: Traits stored before read back
  Given a trait stored by 0.2
  Then it loads unchanged, with no rule
```

## Constraints
- The kernel stays free of IO and of the clock (ADR-008); which other records to compare is given by the caller.
- Traits and types stored before read back unchanged (ADR-011). `lib.rs`: only this task's own lines (ADR-012).
- Base traits stay immutable.

## Out of scope
- Refusing writes in the database (TSK-050), the exit code (TSK-053), the pack's reservation types (TSK-054).
- Warnings instead of refusals; applying the rule to `change`.

## Testing notes
- Kernel tests with records and times given directly.

## Release notes
- Traits can declare an exclusive time window: no two open records for the same key may overlap.

## Log
- 2026-11-18 Leader: references set by the librarian @ 555ca9e.
- 2026-11-18 Leader: dispatched to the worker (wave 1), branch from release/0.3 @ 8cf0355.
