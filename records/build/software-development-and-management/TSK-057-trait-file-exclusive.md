---
id: TSK-057
title: "CLI: the exclusive-window rule in trait files and trait show"
status: completed
requirement: REQ-003
release: 0.3
branch: task/TSK-057-trait-file-exclusive
depends_on: [TSK-049]
scope: [crates/cli/src/commands/traits/file.rs, crates/cli/src/commands/traits/report.rs, crates/cli/tests/traits_exclusive*.rs, wiki/pages/cli/traits.md, wiki/pages/metamodel/fields-and-traits/exclusive-windows.md, crates/cli/src/commands/traits/mod.rs (edit_trait only)]
wiki:
  - wiki/pages/cli/errors/README.md   # exit code 1 for a refused file, how errors name the field
  - wiki/pages/cli/commands.md   # shared command conventions (--json, temporary database in tests)
  - wiki/pages/development/rust.md   # Rust rules for the change
  - wiki/pages/cli/packs/import.md   # how pack import carries the same rule, for comparison
rounds: { review: 2/3, defect: 0/3 }
approved_by: owner (chat, 2026-11-18 — REQ-003 "Approved")
---
## Must read
[worker, reviewer]
- wiki/pages/cli/traits.md   # closest model: the trait file keys and trait show; the page this task updates
- wiki/pages/metamodel/fields-and-traits/exclusive-windows.md   # the rule, its serde form, the refusals the kernel gives (TSK-049)
- wiki/pages/metamodel/writing-a-pack.md   # the rule's file form, which the trait file must share
- wiki/pages/metamodel/development.md   # ADR-011: unknown keys refused, write/read symmetry between file and stored form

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
- 2026-11-18 Leader: references set by the librarian @ d48e335; scope adds
  wiki/pages/metamodel/fields-and-traits/exclusive-windows.md (it says the trait file has no key for the rule).
- 2026-11-18 Leader: dispatched to the worker (wave 2), branch from release/0.3 @ 13ebfb9.
- 2026-11-18 Leader: worker submission @ 635df7a (on release/0.3 @ 13ebfb9); `trait edit` accepts and ignores an
  `[exclusive]` table (edit_trait in mod.rs out of scope). Wiki lines (worker):
  Wiki: must-read wiki/pages/cli/traits.md — the trait file keys and the `show` output table (human fields, `--json` as stored), both of which I extended
  Wiki: must-read wiki/pages/metamodel/fields-and-traits/exclusive-windows.md — the kernel checks the rule on add_custom, and the refusals start with "exclusive window: ..." and name the field, so the CLI only parses and passes the rule on
  Wiki: must-read wiki/pages/metamodel/writing-a-pack.md — the pack form `[traits.exclusive]` with `on`/`start`/`end`; the trait file uses the same keys under `[exclusive]`, as it does for the other trait keys
  Wiki: must-read wiki/pages/metamodel/development.md — ADR-011 unknown keys refused: using the kernel's `deny_unknown_fields` `ExclusiveWindow` covers this (tested)
  Wiki: updated wiki/pages/cli/traits.md — the `[exclusive]` key of trait files and its refusals, `edit` ignoring the rule, `show` printing the rule, the new test file
  Wiki: updated wiki/pages/metamodel/fields-and-traits/exclusive-windows.md — the trait file now takes the rule as `[exclusive]` (TSK-057); this replaces "without it as of TSK-049"
- 2026-11-18 Leader: sent to the reviewer (round 1).
- 2026-11-18 Leader: review round 1 — CHANGES REQUESTED: (1, blocking) `trait edit` now accepts an `[exclusive]`
  table and drops it silently (it was refused before). Non-blocking: (2) traits.md quotes the refusal prefix wrongly
  and lists two of four refusals; (3) nitpick. Merge with release/0.3 @ cba34aa passes all checks. Decision: scope
  adds traits/mod.rs (edit_trait); an edit file whose rule differs from the stored one is refused, an equal one
  accepted. Sent back (round 2/3). Wiki lines (reviewer):
  Wiki: must-read wiki/pages/cli/traits.md — `edit` takes the whole file and only safe edits pass; trait files refuse unknown keys (ADR-011); `show` and `add`/`edit` give the same output
  Wiki: must-read wiki/pages/metamodel/fields-and-traits/exclusive-windows.md — `TraitEdit` cannot change the rule ("edit keeps the rule as it is"), which is why an edit file carrying one is dropped (finding 1); refusals start with "exclusive window: ..."
  Wiki: must-read wiki/pages/metamodel/writing-a-pack.md — pack form `[traits.exclusive]` with `on`, `start`, `end`; the trait file's `[exclusive]` matches it
  Wiki: must-read wiki/pages/metamodel/development.md — Rule (ADR-011): stored or imported types refuse unknown keys, because a permissive reader drops input without a sound (basis of finding 1)
  Wiki: read wiki/pages/development/reviewing.md (merge-tree and detached-worktree merge check; trait probe sequence)
  Wiki: missing — no page says that a key added to a reader shared by `add` and `edit` must be refused or applied by both commands. I noted the probe in /home/adam/projects/itil-mngr/agents/reviewer/shared-file-reader-probes.md for the librarian.
- 2026-11-18 Leader: worker submission round 2 @ 7b09af2 (branch rebased onto 9dc4742): `trait edit` refuses an
  added, changed or removed rule (exit 1); traits.md quotes the real refusals. Wiki lines (worker):
  Wiki: must-read wiki/pages/cli/traits.md — `edit` reads the whole file, with fields as the complete new list; following that, a missing `[exclusive]` counts as removing the rule
  Wiki: must-read wiki/pages/metamodel/fields-and-traits/exclusive-windows.md — `TraitEdit` cannot change the rule, so the CLI has to refuse a change instead of passing it on
  Wiki: must-read wiki/pages/metamodel/writing-a-pack.md — the rule's file form (`on`/`start`/`end`) is unchanged from round 1
  Wiki: must-read wiki/pages/metamodel/development.md — ADR-011 "drops a typo without a sound": the reason for refusing instead of ignoring
  Wiki: updated wiki/pages/cli/traits.md — the real refusal prefix and all four `add` refusals; the `edit` refusal of a changed, added or removed rule; the new test files
- 2026-11-18 Leader: sent to the reviewer (round 2).
- 2026-11-18 Leader: review round 2 — PASS (merge with release/0.3 @ 66998ab passes all groups). Noted, not
  defects: the rule is compared outside the write transaction; for a base trait the rule refusal comes first.
  Wiki lines (reviewer):
  Wiki: must-read wiki/pages/cli/traits.md — `edit` takes the whole file, so a missing `[exclusive]` reads as removing the rule; the page now describes the refusal
  Wiki: must-read wiki/pages/metamodel/fields-and-traits/exclusive-windows.md — `TraitEdit` cannot change the rule, so the CLI has to refuse a change before the kernel edit
  Wiki: must-read wiki/pages/metamodel/writing-a-pack.md — the trait file's `[exclusive]` keeps the pack's `on`/`start`/`end` form (no change in round 2)
  Wiki: must-read wiki/pages/metamodel/development.md — ADR-011: a permissive reader "drops a typo without a sound"; the fix ends that drop for `edit`
  Wiki: read wiki/pages/development/reviewing.md (checking the merge result in a detached worktree)
- 2026-11-18 Leader: merged into release/0.3 (2256ebe); `scripts/check.sh` all groups pass.
