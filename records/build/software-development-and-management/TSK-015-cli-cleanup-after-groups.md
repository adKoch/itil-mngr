---
id: TSK-015
title: "CLI: clean-up after the command groups"
status: completed
requirement: REQ-001
release: 0.1
branch: task/TSK-015-cli-cleanup
depends_on: [TSK-010, TSK-011, TSK-012, TSK-013]
scope: [crates/cli/src/cli.rs, crates/cli/src/main.rs, crates/cli/src/failure.rs, crates/cli/src/failure/tests.rs, crates/cli/src/context.rs, crates/cli/tests/command_groups.rs, wiki/pages/cli/**]
wiki:
  - wiki/pages/architecture/README.md   # the cli is an adapter; shared files (cli.rs, failure.rs, context.rs) serve all groups
  - wiki/pages/development/rust.md   # allow(dead_code) and style limits; binary tests in crates/cli/tests/
  - wiki/pages/development/wiki.md   # editing wiki pages (the "not built yet" lines in cli/README.md); guidelines.md for form
rounds: { review: 1/3, defect: 0/3 }
approved_by: owner (chat, 2026-10-11 — M2 scope "3. ok")
---
## Must read
[worker, reviewer]
- wiki/pages/cli/README.md   # closest model and a page this task edits: groups, exit codes, Failure cases
- wiki/pages/cli/commands.md   # how groups register in cli.rs and what Context and Failure provide

## Goal
Once every command group is built, the shared CLI files no longer carry what was only there while the groups were
built in parallel, so `itil --help` and the code say what is true.

## Acceptance criteria
```gherkin
Scenario: Help shows every group as built
  When `itil --help` runs
  Then no group is marked "(not built yet)", and the not-built path and its test are gone

Scenario: No leftover allowances
  Given the shared cli files
  Then no `#[allow(dead_code)]` remains for code that is now used, and `exit_code` names every `Failure` case without
    a wildcard arm

Scenario: Names match what they return
  Then the method returning `GlobalOptions` is called `global_options`
```

## Constraints
- No behaviour change beyond the help text and removing the not-built path; every check group passes.

## Out of scope
- The command groups' own modules.

## Testing notes
- Binary tests for `--help`; the rest is visible in the code.

## Release notes
- `itil --help` lists every command group as available.

## Log
- 2026-10-11 Leader: created from the TSK-009 and TSK-011 reviews (leftovers in shared files while groups were built
  in parallel).
- 2026-10-11 Leader: also wiki/pages/cli/README.md's "not built yet" lines for the built groups (TSK-011 review, finding 2).
- 2026-10-11 Leader: TSK-012 passed review but its merge into release/0.1 turns lint red (`Failure::NotBuilt` is never
  constructed once every group is built). The resolved merge (d18daf3) is the start of this task's branch instead;
  TSK-012 reaches release/0.1 together with this task. Merge resolution: the not-built test in command_groups.rs was
  dropped (no group is unbuilt), the cli README lists every group.
- 2026-10-11 Leader: dispatched on task/TSK-015-cli-cleanup @ d18daf3.
- 2026-10-11 Leader: worker submission @ 33425a2; crates/cli/src/failure/tests.rs accepted and added to scope (it holds
  the not-built test the first criterion removes). Wiki lines (worker):
  Wiki: must-read wiki/pages/cli/README.md — the "Errors and exit codes" section said exit code 2 also covers a group not built yet; I removed that part
  Wiki: must-read wiki/pages/cli/commands.md — groups register in src/cli.rs and use the shared `Failure::rejected` ("Add a `Failure` case only for a new exit code"), so Rejected and rejected() are in use and their allowances could go
  Wiki: read wiki/pages/development/rust.md, wiki/pages/architecture/README.md
  Wiki: updated wiki/pages/cli/README.md
- 2026-10-11 Leader: review round 1 — PASS. Wiki lines (reviewer):
  Wiki: must-read wiki/pages/cli/README.md — exit code 1 for refusals, rejected input and output failures, and 2 for usage errors from clap; I checked the edited line against `exit_code` and the binary.
  Wiki: must-read wiki/pages/cli/commands.md — "Add a `Failure` case only for a new exit code", so removing the only case with exit code 2 leaves `Failure` consistent with the page.
  Wiki: also used .claude/rules/clean-code.md (one `match` over every case is the preferred form)
  Wiki: read wiki/pages/development/rust.md and wiki/pages/development/wiki.md (via the wiki check group and the 120-character check)
- 2026-10-11 Leader: merged into release/0.1 together with TSK-012; `scripts/check.sh` all groups pass on the merge.
