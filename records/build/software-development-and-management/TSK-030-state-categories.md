---
id: TSK-030
title: "Kernel: state categories in workflows"
status: completed
requirement: REQ-002
release: 0.2
branch: task/TSK-030-state-categories
depends_on: []
scope: [crates/kernel/src/types.rs, crates/kernel/src/types/workflow.rs, crates/kernel/src/types/workflow/**, crates/kernel/src/types/error.rs, crates/kernel/src/types/rules.rs, crates/kernel/src/types/tests.rs, crates/kernel/src/types/tests/**, crates/kernel/src/lib.rs, crates/cli/pack/types/*.toml, crates/cli/src/commands/types/**, crates/cli/tests/types*.rs, crates/storage/tests/state_categories*.rs, wiki/pages/metamodel/types-and-records.md, wiki/pages/metamodel/type-example.md, wiki/pages/metamodel/itil-pack.md, wiki/pages/cli/types.md, wiki/pages/storage/README.md]
wiki:
  - wiki/pages/metamodel/type-example.md   # the type file form, which gains a category per state
  - wiki/pages/storage/README.md   # how stored types are loaded and the schema, for 0.1 types without categories
  - wiki/pages/cli/pack.md   # the pack files are compiled in and parsed at once; a bad one panics
  - wiki/pages/testing/README.md   # temporary database files, never the default one
  - wiki/pages/development/rust.md   # file size limit and tests in child modules
rounds: { review: 1/3, defect: 0/3 }
approved_by: owner (chat, 2026-10-13 — REQ-002 "approved")
---
## Must read

[worker, reviewer]
- wiki/pages/metamodel/types-and-records.md   # closest model: workflow, `required_on` and what `TypeCatalog::add` refuses
- wiki/pages/metamodel/itil-pack.md   # the six pack types, their states and workflows, which get categories
- wiki/pages/cli/types.md   # what `type show` and `type describe` print, to show the category
- wiki/pages/metamodel/development.md   # ADR-011: unknown keys refused, stored types read back what was written

[tester]
- wiki/pages/cli/types.md   # what `type show` and `type describe` print, exit codes and `--json`
- wiki/pages/metamodel/itil-pack.md   # the states of the pack types, to judge their categories

## Goal
Every workflow state has a category — new, active, waiting, done or cancelled — so filters and views can ask for "open" or "ongoing" records across types whose state names differ (REQ-002 §2.4).

## Acceptance criteria
```gherkin
Scenario: A type declares categories
  Given a type file whose workflow gives each state a category
  When it is added
  Then `itil type show` and `itil --json type describe` show each state's category

Scenario: Every state needs one category
  When a type file leaves a state without a category, or names an unknown one
  Then it is refused naming the state

Scenario: The pack has categories
  Then every state of the six pack types has the category its meaning gives (e.g. change implement → active,
    incident on_hold → waiting, closed → done, cancelled → cancelled)

Scenario: Types stored by 0.1 still load
  Given a database made by 0.1
  When it is opened
  Then its types load, each state with a category derived from the workflow, and nothing is refused
```

## Constraints
- The kernel holds the rule; no new crate.
- Crate roots (`lib.rs`): only this task's own lines (ADR-012). Stored data refuses unknown keys and reads back
  what was written (ADR-011). Tests use temporary database files, never the default one.

## Out of scope
- Filtering by category (TSK-031, TSK-036).

## Testing notes
- Kernel unit tests; a storage test opening a 0.1-shaped type; binary tests for show and describe.

## Release notes
- Workflow states have categories (new, active, waiting, done, cancelled).

## Log
- 2026-10-13 Leader: created from REQ-002 (v0.2 plan).
- 2026-10-13 Leader: referenced (librarian @ 066488d); dispatched on its branch.
- 2026-10-13 Leader: worker submission @ 2ab0745. Leader decision: a type file with no `categories` at all is accepted
  with derived categories (the same path reads 0.1 rows, and 0.1 files keep working); a file that gives categories
  must give one per state. Pack categories are the worker's reading, recorded in itil-pack.md, for the owner at the RC.
  Wiki lines (worker):
  Wiki: must-read wiki/pages/metamodel/types-and-records.md — `TypeCatalog::add` lists what a type is refused for; the category check joins that list via `Workflow::check`
  Wiki: must-read wiki/pages/metamodel/itil-pack.md — the six types and their states in order, which got categories (every type ends in `cancelled`)
  Wiki: must-read wiki/pages/cli/types.md — `show --json` is the type as stored, and parse errors are one `not a valid type file ... (line N)` line, so an unknown category is reported there
  Wiki: must-read wiki/pages/metamodel/development.md — ADR-011: Workflow must keep refusing unknown keys, and stored types must read back what was written (tested in storage/tests/state_categories.rs)
  Wiki: read wiki/pages/development/reviewing.md, wiki/pages/development/rust.md, wiki/pages/storage/README.md, wiki/pages/cli/pack.md, wiki/pages/testing/README.md
  Wiki: updated wiki/pages/metamodel/types-and-records.md (new "State categories" section, and a "Records" heading for the existing record text), wiki/pages/metamodel/type-example.md, wiki/pages/metamodel/itil-pack.md (new "State categories" section), wiki/pages/cli/types.md, wiki/pages/storage/README.md
  Wiki: missing glossary term "state category" in wiki/pages/glossary/metamodel.md (outside scope; nothing there became untrue)
- 2026-10-13 Leader: review round 1 — PASS (checked against a real v0.1.0 database). For the owner at the RC: a 0.1
  database cannot take the new pack's categories through `pack import` (key in use, different content); incident and
  problem `resolved = done` could be read as `waiting`. Wiki lines (reviewer):
  Wiki: must-read wiki/pages/metamodel/types-and-records.md — TypeCatalog::add refuses a workflow with unknown states; the change adds StateWithoutCategory to that list and checks it in Workflow::check
  Wiki: must-read wiki/pages/metamodel/itil-pack.md — the six pack types and their state order; I compared each pack category against it and the new State categories section
  Wiki: must-read wiki/pages/cli/types.md — show prints the states, and describe puts the workflow under x-itil; both now carry the categories, which I checked by hand
  Wiki: must-read wiki/pages/metamodel/development.md — ADR-011 (unknown keys refused, stored data reads back as written); I checked that WorkflowForm keeps deny_unknown_fields and that explicit categories read back equal (pack export/import says unchanged)
  Wiki: read wiki/pages/development/reviewing.md, wiki/pages/storage/README.md, wiki/pages/metamodel/type-example.md
  Wiki: also used .claude/rules/clean-code.md (file and function limits)
  Wiki: missing how to make a real older-release database to review a compatibility claim — I put a note at /home/adam/projects/itil-mngr/agents/reviewer/old-release-database.md for the librarian
- 2026-10-13 Leader: merged into release/0.2; `scripts/check.sh` all groups pass.
