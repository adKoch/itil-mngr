---
id: TSK-010
title: "CLI: trait commands"
status: submitted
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
rounds: { review: 0/3, defect: 0/3 }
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
