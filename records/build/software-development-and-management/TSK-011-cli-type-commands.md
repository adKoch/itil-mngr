---
id: TSK-011
title: "CLI: type commands and JSON Schema"
status: submitted
requirement: REQ-001
release: 0.1
branch: task/TSK-011-type-commands
depends_on: [TSK-008, TSK-009]
scope: [Cargo.toml, crates/cli/Cargo.toml, Cargo.lock, wiki/pages/cli/README.md, crates/cli/src/commands/types/**, crates/cli/tests/types*.rs, wiki/pages/cli/types.md]
wiki:
  - wiki/pages/storage/README.md   # add_type and type_catalog, what storage persists
  - wiki/pages/storage/development.md   # a rule checked on read must be checked on write
  - wiki/pages/development/rust.md   # binary tests in crates/cli/tests/, style limits
  - wiki/pages/glossary/metamodel.md   # terms: type, prefix and key, workflow, required_on
rounds: { review: 0/3, defect: 0/3 }
approved_by: owner (chat, 2026-10-11 — M2 scope "3. ok")
---
## Must read
[worker, reviewer]
- wiki/pages/metamodel/types-and-records.md   # closest model: type catalog, workflow, required_on, a type example (the serde form)
- wiki/pages/metamodel/fields-and-traits.md   # field kinds, enum values, min/max: what the JSON Schema must carry
- wiki/pages/architecture/README.md   # the cli builds on kernel types and never validates by itself (ADR-008)
- wiki/pages/metamodel/development.md   # unknown keys are refused (ADR-011); the serde form equals what is written

[tester]
- wiki/pages/testing/README.md   # binary and acceptance layers, temporary databases
- wiki/pages/metamodel/types-and-records.md   # what a type file and its describe output must contain

## Goal
Types are created and inspected from the command line, and any type can be described as JSON Schema, so scripts and
agents learn exactly which fields and rules a record of it must satisfy (REQ-001 §2.3, §2.8).

## Acceptance criteria
```gherkin
Scenario: A type is added from a file
  Given the traits it uses, and a TOML file describing the type "change" (prefix CHG) with a workflow
  When `itil type add change.toml` runs
  Then `itil type list` shows it with its prefix; `--json` lists it too

Scenario: A type is shown
  When `itil type show change` runs
  Then its traits, own fields, workflow and required_on rules are printed; with --json, the type as stored

Scenario: A type is described as JSON Schema
  When `itil type describe change` runs
  Then stdout is a JSON Schema with one property per field (traits' and own), each with its kind, enum values,
    min/max, and the required fields
  And the states, transitions and required_on rules are included

Scenario: A refused type names the reason
  Given a type file using a trait not in the library, or with an unknown key
  When it is added
  Then the exit code is 1 and stderr names the trait or the key
```

## Constraints
- Files are TOML (ADR-009); JSON accepted when the file ends in `.json`. Unknown keys are refused (ADR-011).
- The JSON Schema is built from the kernel's types at runtime (the schema is only known then); draft 2020-12.
- Only this command group's module and test files change (TSK-009's layout).
- Tests run the binary against temporary database files.

## Out of scope
- Editing or removing types (later release), the ITIL pack (M3).

## Testing notes
- Binary tests; parse the describe output as JSON and check its properties.

## Release notes
- `itil type list|show|add|describe`; describe prints a JSON Schema for scripts and agents.

## Log
- 2026-10-11 Leader: created from REQ-001 §2.3, §2.8.
- 2026-10-11 Leader: TSK-010 Exception (toml not a dependency yet) → scope widened to the dependency lines of Cargo.toml, crates/cli/Cargo.toml, Cargo.lock and the page's index line in wiki/pages/cli/README.md (shared with the parallel task; Leader resolves the merge).
- 2026-10-11 Leader: review round 1 — CHANGES REQUESTED (218-line test file without exception marker). Finding 2 → TSK-015; finding 3 (NaN/inf min/max lost) → new TSK-016.
