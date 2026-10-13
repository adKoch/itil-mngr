---
id: TSK-041
title: "Types: add a trait to an existing type"
status: completed
requirement: REQ-002
release: 0.2
branch: task/TSK-041-type-edit-add-trait
depends_on: [TSK-030]
scope: [crates/kernel/src/types/catalog.rs, crates/kernel/src/types/catalog_edit.rs, crates/kernel/src/types/catalog_edit/**, crates/kernel/src/types/error.rs, crates/kernel/src/types/tests/edit*.rs, crates/kernel/src/types/tests.rs, crates/storage/src/schema_changes.rs, crates/storage/src/type_edit*.rs, crates/storage/tests/type_edit*.rs, crates/cli/src/commands/types/edit.rs, crates/cli/src/commands/types/mod.rs, crates/cli/tests/types_edit*.rs, wiki/pages/cli/types.md, wiki/pages/metamodel/types-and-records.md]
wiki:
  - wiki/pages/metamodel/fields-and-traits.md   # unique field names; trait removal and restore
  - wiki/pages/storage/persisting/removal.md   # a restored trait's required field is checked on the next change, like this task's
  - wiki/pages/metamodel/development.md   # ADR-011: write/read symmetry for the schema-change event
  - wiki/pages/cli/commands.md   # laying out a command in the types group
  - wiki/pages/metamodel/itil-pack.md   # the pack types a trait may be added to
rounds: { review: 2/3, defect: 0/3 }
approved_by: owner (chat, 2026-10-13 — REQ-002 "approved")
---
## Must read

[worker, reviewer]
- wiki/pages/cli/types.md   # closest model: the type commands, their output and the JSON Schema that describe prints
- wiki/pages/metamodel/types-and-records.md   # `TypeCatalog::add` and its refusals, which the edit repeats
- wiki/pages/cli/traits.md   # `trait edit`: the nearest edit of the library and how it refuses
- wiki/pages/storage/persisting/README.md   # each change saved with its event in one transaction

[tester]
- wiki/pages/cli/types.md   # what type show and describe print
- wiki/pages/cli/errors.md   # the refusals the commands print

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
- 2026-10-13 Leader: dispatched on its branch @ 5823316 (after TSK-030).
- 2026-10-13 Leader: worker submission @ 48ef788 (storage README and persisting/README corrected outside scope,
  ADR-012). Wiki lines (worker):
  Wiki: must-read wiki/pages/cli/types.md — `show --json` is the type as stored, so `edit` prints the edited type through the same `TypeDetail` report
  Wiki: must-read wiki/pages/metamodel/types-and-records.md — `TypeCatalog::add` refuses an unknown trait, a trait used twice and a taken field name; the edit gives the same refusals for one added trait
  Wiki: must-read wiki/pages/cli/traits.md — `trait edit` prints the same as `show` and refusals exit with code 1 naming the key; `type edit` follows this
  Wiki: must-read wiki/pages/storage/persisting/README.md — load the library and catalog, let the kernel accept, then write the row and its event in one `Database::write` transaction
  Wiki: read wiki/pages/storage/persisting/removal.md, wiki/pages/metamodel/development.md, wiki/pages/development/reviewing.md
  Wiki: updated wiki/pages/cli/types.md, wiki/pages/metamodel/types-and-records.md
  Wiki: updated (outside scope, ADR-012) wiki/pages/storage/README.md, wiki/pages/storage/persisting/README.md
- 2026-10-13 Leader: review round 1 — CHANGES REQUESTED: (blocking) cli/README.md command index lacks `type edit`.
  Wiki lines (reviewer):
  Wiki: must-read wiki/pages/cli/types.md — type commands print the type like `show`, and `describe` prints JSON Schema; I checked that edit prints like show and that describe includes `cab_decision`
  Wiki: must-read wiki/pages/metamodel/types-and-records.md — `TypeCatalog::add` refuses a trait missing from the library or used twice, and field names held elsewhere; the edit repeats these (UnknownTrait, TraitAlreadyUsed, FieldNameTaken)
  Wiki: must-read wiki/pages/cli/traits.md — `trait edit` lets only safe edits pass and prints like `show`; the type edit follows that pattern
  Wiki: must-read wiki/pages/storage/persisting/README.md — every accepted change appends its event in the same immediate transaction; `add_trait_to_type` writes the type and `type_edited` inside one `self.write`
  Wiki: read wiki/pages/development/reviewing.md, wiki/pages/cli/packs.md, wiki/pages/cli/commands.md
  Wiki: also used wiki/pages/cli/README.md (command index, finding 1), agents/reviewer/merge-wiki-word-limit.md
  Wiki: missing wiki/pages/cli/commands.md does not say that a new subcommand must be added to the index in cli/README.md
- 2026-10-13 Leader: worker resubmission @ 58bc4c1 (on merge 055e9f9 with TSK-032). Wiki lines (worker):
  Wiki: updated (outside scope, ADR-012) wiki/pages/cli/README.md
- 2026-10-13 Leader: review round 2 — PASS. Wiki lines (reviewer):
  Wiki: must-read wiki/pages/cli/types.md — type commands print the type like `show`, and `describe` prints JSON Schema; I checked again that edit prints like show and that describe includes `cab_decision`
  Wiki: must-read wiki/pages/metamodel/types-and-records.md — `TypeCatalog::add` refuses a trait missing from the library or used twice; the edit repeats these refusals; the page is 598 words after the merge with TSK-032
  Wiki: must-read wiki/pages/cli/traits.md — `trait edit` lets only safe edits pass and prints like `show`; the type edit follows that pattern
  Wiki: must-read wiki/pages/storage/persisting/README.md — each change is saved with its event in one immediate transaction; `add_trait_to_type` does this inside one `self.write`
  Wiki: also used wiki/pages/cli/README.md (finding 1 fix), wiki/pages/development/reviewing.md (merge check in a detached worktree)
- 2026-10-13 Leader: merged into release/0.2; `scripts/check.sh` all groups pass.
