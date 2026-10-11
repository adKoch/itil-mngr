---
id: TSK-010
title: "CLI: trait commands"
status: completed
requirement: REQ-001
release: 0.1
branch: task/TSK-010-trait-commands
depends_on: [TSK-008, TSK-009]
scope: [Cargo.toml, crates/cli/Cargo.toml, Cargo.lock, wiki/pages/cli/README.md, crates/cli/src/commands/traits/**, crates/cli/tests/traits*.rs, wiki/pages/cli/traits.md]
wiki:
  - wiki/pages/metamodel/types-and-records.md   # types using a trait: what removal detaches and how required_on is affected
  - wiki/pages/storage/development.md   # a rule checked on read must be checked on write: test by loading after a change
  - wiki/pages/development/rust.md   # binary tests in crates/cli/tests/, style limits
  - wiki/pages/glossary/metamodel.md   # terms: trait, base trait, custom trait, field kind
rounds: { review: 1/3, defect: 0/3 }
approved_by: owner (chat, 2026-10-11 — M2 scope "3. ok")
---
## Must read
[worker, reviewer]
- wiki/pages/metamodel/fields-and-traits.md   # closest model: the trait library, safe-edit rule, field kinds and checks
- wiki/pages/storage/README.md   # add_trait, edit_trait, plan_trait_removal, remove_trait and the RemovalImpact it returns
- wiki/pages/architecture/README.md   # the cli reads the clock and calls kernel and storage; it never validates (ADR-008)
- wiki/pages/metamodel/development.md   # unknown keys are refused (ADR-011); trait removal and edit pitfalls

[tester]
- wiki/pages/testing/README.md   # binary and acceptance layers, temporary databases
- wiki/pages/metamodel/fields-and-traits.md   # what a trait file and its checks mean

## Goal
The owner, scripts and agents manage the trait library from the command line: list, show, add, edit and remove
custom traits, with a removal that shows its impact before anything changes (REQ-001 §2.2, ADR-005).

## Acceptance criteria
```gherkin
Scenario: A custom trait is added from a file
  Given a TOML file describing the trait "vendor" with a text field "vendor_name"
  When `itil trait add vendor.toml` runs
  Then `itil trait list` shows "vendor" as custom, and `itil --json trait list` lists it with its origin

Scenario: A trait is shown
  When `itil trait show vendor` runs
  Then its fields, kinds and declared checks are printed; with --json, the trait as it is stored

Scenario: A refused trait names the reason
  Given a trait whose field name is already taken
  When it is added
  Then the exit code is 1 and stderr names the field and where it is taken

Scenario: Edits follow the safe-edit rule
  When `itil trait edit vendor.toml` adds an optional field
  Then it is accepted; an edit that renames a field or changes its kind is refused with exit code 1

Scenario: A removal shows its impact first
  Given "vendor" used by "change", with records holding "vendor_name"
  When `itil trait remove vendor` runs
  Then the impact is printed (types, required_on rules, records holding values) and nothing changes
  And `itil trait remove vendor --yes` removes it and clears its fields
```

## Constraints
- Files are TOML (ADR-009); JSON accepted when the file ends in `.json`. Unknown keys are refused (ADR-011).
- Only this command group's module and test files change (TSK-009's layout); validation stays in the kernel.
- Tests run the binary against temporary database files.

## Out of scope
- Base traits from a pack (M3), export and import of the library (M3).

## Testing notes
- Binary tests with assert_cmd; a type using the trait can be set up through the storage crate in the test, or with
  `itil type add` once TSK-011 has merged.

## Release notes
- `itil trait list|show|add|edit|remove` manage the trait library.

## Log
- 2026-10-11 Leader: created from REQ-001 §2.2.
- 2026-10-11 Leader: TSK-010 Exception (toml not a dependency yet) → scope widened to the dependency lines of Cargo.toml, crates/cli/Cargo.toml, Cargo.lock and the page's index line in wiki/pages/cli/README.md (shared with the parallel task; Leader resolves the merge).
- 2026-10-11 Leader: worker submission @ ecc934a (decisions: command_groups.rs line and `serde` accepted). Wiki lines (worker):
  Wiki: must-read wiki/pages/metamodel/fields-and-traits.md — safe edits are exactly a name or description change plus an added non-required field, and the edit takes the complete new field list
  Wiki: must-read wiki/pages/storage/README.md — `plan_trait_removal` returns a `RemovalImpact` (plan plus `records_holding_values`) and `remove_trait` clears the fields in one transaction
  Wiki: must-read wiki/pages/architecture/README.md — read earlier through the CLI page, which says the cli never validates (ADR-008)
  Wiki: must-read wiki/pages/metamodel/development.md — unknown keys are refused (ADR-011), so the trait file refuses them too
  Wiki: also used wiki/pages/cli/README.md, wiki/pages/cli/commands.md, wiki/pages/development/rust.md (approved crates, versions in `[workspace.dependencies]`)
  Wiki: created wiki/pages/cli/traits.md
  Wiki: updated wiki/pages/cli/README.md
- 2026-10-11 Leader: review round 1 — CHANGES REQUESTED: (blocking) 26-line `impact_lines`. Wiki lines (reviewer):
  Wiki: must-read wiki/pages/metamodel/fields-and-traits.md — only new fields may be added; changing or removing part of an existing field is refused (confirmed: making a field required and dropping a field were both refused)
  Wiki: must-read wiki/pages/storage/README.md — `plan_trait_removal(key)` returns a `RemovalImpact` (the plan plus records holding values) and changes nothing; `remove_trait` does it in one transaction
  Wiki: must-read wiki/pages/architecture/README.md — dependencies point inward (ADR-008); the cli only parses files, calls storage and prints, with no validation of its own
  Wiki: must-read wiki/pages/metamodel/development.md — Rule (ADR-011): stored kernel types refuse unknown keys; the trait file does the same through `deny_unknown_fields` on `TraitFile` and on `FieldDefinition`
  Wiki: also used wiki/pages/storage/development.md, wiki/pages/development/rust.md, wiki/guidelines.md, records ADR-009 (approved crates)
  Wiki: missing — no page states an input-size bound for owner files read by the cli
- 2026-10-11 Leader: worker resubmission @ fe79dcf. Wiki lines (worker):
  Wiki: no page needed a change this round; `wiki/pages/cli/traits.md` already says add and edit print the same as show.
- 2026-10-11 Leader: review round 2 — PASS. Wiki lines (reviewer):
  Wiki: must-read wiki/pages/metamodel/fields-and-traits.md — only new fields may be added; a change to an existing field is refused (unchanged this round, still holds)
  Wiki: must-read wiki/pages/storage/README.md — `add_trait` re-adds through the kernel and stores what it accepted; reading it back after `add` therefore shows the stored trait
  Wiki: must-read wiki/pages/architecture/README.md — the cli parses, calls storage and prints; the fix adds no validation to the cli (ADR-008)
  Wiki: must-read wiki/pages/metamodel/development.md — Rule (ADR-011): unknown keys are refused; the shorter error still names the unknown key and its line
  Wiki: read wiki/pages/cli/traits.md (the add/edit output row is true again)
- 2026-10-11 Leader: merged into release/0.1 after TSK-011 (conflicts in Cargo.toml, command_groups.rs and the cli
  README index kept both sides). Non-blocking left: a TOML syntax error message can span two lines; no file-size
  bound on owner files.
