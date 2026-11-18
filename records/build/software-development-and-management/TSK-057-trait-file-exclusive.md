---
id: TSK-057
title: "CLI: the exclusive-window rule in trait files and trait show"
status: submitted
requirement: REQ-003
release: 0.3
branch: task/TSK-057-trait-file-exclusive
depends_on: [TSK-049]
scope: [crates/cli/src/commands/traits/file.rs, crates/cli/src/commands/traits/report.rs, crates/cli/tests/traits_exclusive*.rs, wiki/pages/cli/traits.md]
wiki:
rounds: { review: 0/3, defect: 0/3 }
approved_by: owner (chat, 2026-11-18 — REQ-003 "Approved")
---
## Must read

## Goal
A person or agent can write the exclusive-window rule of TSK-049 in a trait file for `itil trait add`, and
`itil trait show` prints it, so the general rule is usable from the CLI and not only through packs (REQ-003 §2.1).

## Acceptance criteria
```gherkin
Scenario: A trait file with the rule
  Given a trait file with fields resource, start and end and an exclusive rule on resource, window start to end
  When `itil trait add` reads it
  Then the trait is added, and `itil trait show` prints the rule in words; `--json` gives it as stored

Scenario: A rule that cannot work
  When the file's rule names a missing field, or a start that is not a datetime
  Then exit code 1, naming the rule and the field

Scenario: Trait files without the rule
  Then every trait file accepted in 0.2 is accepted the same
```

## Constraints
- The rule's file form is the same as in pack files (TSK-049, `metamodel/writing-a-pack.md`).
- Tests use temporary database files.

## Out of scope
- Writes refused by the rule (TSK-050), exit code 3 (TSK-053).

## Testing notes
- Binary tests through `itil trait add` and `trait show`.

## Release notes
- Trait files can declare an exclusive time window; `trait show` prints it.

## Log
- 2026-11-18 Leader: created from the TSK-049 submission (gap: the CLI's trait file has no key for the rule).
