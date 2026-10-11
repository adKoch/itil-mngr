---
id: TSK-013
title: Relations between records (kernel, storage, itil link)
status: submitted
requirement: REQ-001
release: 0.1
branch: task/TSK-013-relations
depends_on: [TSK-007, TSK-008, TSK-009]
scope: [crates/kernel/src/lib.rs, crates/kernel/src/relations.rs, crates/kernel/src/relations/**, crates/storage/**, crates/cli/src/commands/links/**, crates/cli/tests/links*.rs, Cargo.toml, Cargo.lock, wiki/pages/metamodel/relations.md, wiki/pages/metamodel/README.md, wiki/pages/storage/**, wiki/pages/cli/links.md]
wiki:
rounds: { review: 0/3, defect: 0/3 }
approved_by: owner (chat, 2026-10-11 — M2 scope "3. ok")
---
## Must read

## Goal
Records are linked to each other by named relations — an incident caused by a change, a change that resolves a
problem — which are the backbone of ITIL work (REQ-001 §2.5).

## Acceptance criteria
```gherkin
Scenario: Two records are linked
  Given the records INC-1 and CHG-3
  When `itil link add INC-1 caused_by CHG-3` runs
  Then `itil link list INC-1` shows it as outgoing, `itil link list CHG-3` shows it as incoming, and --json gives both

Scenario: Only known relation kinds
  When a link of the kind "blames" is added
  Then it is refused with exit code 1, listing the known kinds: caused_by, resolves, depends_on, affects, duplicates,
    relates_to

Scenario: Bad links are refused
  Then a link to an unknown record, a record linked to itself, and the same link twice are each refused

Scenario: A link is removed
  When `itil link remove INC-1 caused_by CHG-3` runs
  Then neither record lists it any more

Scenario: Links are kept and logged
  Given links added and removed
  When the database is opened again
  Then the links read back, refer to the records' ids (ADR-010), and each add and remove is an event of the source
    record
```

## Constraints
- The relation kinds are a fixed set in the kernel for 0.1; the kernel validates, storage persists in one
  transaction with the event, the CLI changes only its own module and test files (TSK-009's layout).
- The schema change is the next numbered migration after TSK-007's.
- Tests use temporary database files.

## Out of scope
- Custom relation kinds, cascades over relations (automation, ADR-006), graph queries.

## Testing notes
- Kernel unit tests, storage integration tests, binary tests for the commands.

## Release notes
- `itil link add|remove|list` connect records with named relations.

## Log
- 2026-10-11 Leader: created from REQ-001 §2.5.
