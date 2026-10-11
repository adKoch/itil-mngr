---
id: TSK-019
title: "The ITIL pack: base traits and six types in every new database"
status: submitted
requirement: REQ-001
release: 0.1
branch: task/TSK-019-itil-pack
depends_on: []
scope: [crates/storage/src/schema_changes.rs, crates/storage/src/database.rs, crates/storage/src/lib.rs, crates/storage/tests/base_traits*.rs, crates/cli/pack/**, crates/cli/src/pack.rs, crates/cli/src/pack/**, crates/cli/src/main.rs, crates/cli/src/context.rs, crates/cli/src/commands/db/**, crates/cli/tests/support/**, crates/cli/tests/db*.rs, crates/cli/tests/pack*.rs, crates/acceptance/tests/cli_support/**, wiki/pages/cli/README.md, wiki/pages/cli/pack.md, wiki/pages/metamodel/itil-pack.md, wiki/pages/metamodel/README.md]
wiki:
rounds: { review: 0/3, defect: 0/3 }
approved_by: owner (chat, 2026-10-11 — M3 plan "ok", with questions 1 (a) and 2 as proposed)
---
## Must read

## Goal
A new database starts with the ITIL defaults, so `itil record create incident` works on a fresh install
(REQ-001 §2.7, §1: "with the ITIL defaults available from the first start").

## Acceptance criteria
```gherkin
Scenario: A new database has the pack
  Given no database file
  When `itil type list` runs
  Then incident (INC), problem (PRB), change (CHG), service_request (REQ), release (REL) and task (TSK) are listed
  And `itil trait list` shows assignment, prioritization, categorization, service_context, planned_window and
    resolution as base traits

Scenario: Base traits are fixed
  When a base trait is edited or removed
  Then it is refused with exit code 1, naming the trait as a base trait

Scenario: An empty database on request
  When `itil db init --empty` runs for a new file
  Then the file has no traits and no types; `itil db init` without --empty creates it with the pack
  And either is refused, naming the file, when the file already exists

Scenario: Existing databases are left alone
  Given a database file created before, with or without the pack
  When any command opens it
  Then no trait or type is added

Scenario: The pack works end to end
  When an incident is created and moved new → in_progress → resolved → closed
  Then each move is saved
  And a change moved to authorize without backout_plan is refused naming it
```

## Constraints
- The pack's content is the owner-approved list in the release plan (M3, question 2): traits and fields, the six
  types with their prefixes, workflows, own fields and required_on rules; impact, urgency and priority are 1–4; a
  record can be cancelled from any state before closed where ITIL needs it.
- The pack is TOML files in the repository compiled into the binary, in the same form `itil trait add` and
  `itil type add` read (export and import, TSK-021, will use it). Loading it is one transaction.
- The kernel validates (base traits through `TraitLibrary::add_base`); no new crate.
- Other command groups' tests keep testing what they tested; their shared test support may create empty databases.
- Crate roots (`lib.rs`): only this task's own lines (ADR-012).

## Out of scope
- Export and import (TSK-021), changing the pack after it is loaded, pack versions.

## Testing notes
- Binary tests on temporary database files; storage tests for adding base traits.

## Release notes
- New databases start with the ITIL pack: six base traits and the types incident, problem, change, service request,
  release and task; `itil db init --empty` for a bare one.

## Log
- 2026-10-11 Leader: created from REQ-001 §2.7; owner decisions 2026-10-11 ("ok"): load on creating a new database,
  `itil db init --empty` to skip; pack content as proposed.
