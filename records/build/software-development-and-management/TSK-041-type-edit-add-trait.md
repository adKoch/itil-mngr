---
id: TSK-041
title: "Types: add a trait to an existing type"
status: submitted
requirement: REQ-002
release: 0.2
branch: task/TSK-041-type-edit-add-trait
depends_on: [TSK-030]
scope: [crates/kernel/src/types/catalog.rs, crates/kernel/src/types/catalog_edit.rs, crates/kernel/src/types/catalog_edit/**, crates/kernel/src/types/error.rs, crates/kernel/src/types/tests/edit*.rs, crates/kernel/src/types/tests.rs, crates/storage/src/schema_changes.rs, crates/storage/src/type_edit*.rs, crates/storage/tests/type_edit*.rs, crates/cli/src/commands/types/edit.rs, crates/cli/src/commands/types/mod.rs, crates/cli/tests/types_edit*.rs, wiki/pages/cli/types.md, wiki/pages/metamodel/types-and-records.md]
wiki:
rounds: { review: 0/3, defect: 0/3 }
approved_by: owner (chat, 2026-10-13 — REQ-002 "approved")
---
## Must read

## Goal
A trait can be added to a type that already has records, including a pack type, so a team can extend the defaults (e.g. a CAB trait on `change`) without a new type (REQ-002 §2.8).

## Acceptance criteria
```gherkin
Scenario: A trait is added to a type
  Given the custom trait cab_approval and the pack type change with records
  When `itil type edit change --add-trait cab_approval` runs
  Then the type lists the trait, existing records stay valid with the new fields empty, and new records can set them

Scenario: A clashing or unknown trait is refused
  When the trait is unknown, already on the type, or has a field name the type already has
  Then it is refused naming it, and nothing changes

Scenario: Logged and kept
  Then the edit is logged as a schema change and reads back after reopening; `type describe` includes the fields
```

## Constraints
- A required field of the added trait does not make existing records invalid on load (they are checked on their next
  change, like a restored trait).
- Crate roots (`lib.rs`): only this task's own lines (ADR-012). Stored data refuses unknown keys and reads back
  what was written (ADR-011). Tests use temporary database files, never the default one.

## Out of scope
- Removing a trait from a type, required_on edits, workflow edits.

## Testing notes
- Kernel unit tests, storage tests, binary tests.

## Release notes
- `itil type edit --add-trait` extends an existing type, pack types included.

## Log
- 2026-10-13 Leader: created from REQ-002 (v0.2 plan).
