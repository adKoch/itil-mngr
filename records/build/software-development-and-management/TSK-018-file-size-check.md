---
id: TSK-018
title: "Lint: the 300-line file ceiling is checked"
status: completed
requirement: REQ-001
release: 0.1
branch: task/TSK-018-file-size-check
depends_on: []
scope: [scripts/lib/*.py, scripts/lib/groups.sh, wiki/pages/development/rust.md, wiki/pages/development/README.md, wiki/pages/testing/README.md, docs/checks.md]
wiki:
  - wiki/pages/development/README.md   # index this task may extend
  - wiki/pages/development/wiki.md   # how the other check scripts (wiki, width) are written and kept
  - wiki/pages/architecture/README.md   # the kernel dependency check, the model lint script
rounds: { review: 2/3, defect: 0/3 }
approved_by: owner (chat, 2026-10-11 — M3 plan "ok"; rule from owner 2026-10-11 "no, split it")
---
## Must read
[worker, reviewer]
- wiki/pages/testing/README.md   # closest model: the lint group, its scripts and the 300 s budget (ADR-008); names the checks it lists
- wiki/pages/development/rust.md   # the style limits (200 soft, 300 hard) the check enforces

[tester]
- wiki/pages/testing/README.md   # check groups and how to run one

## Goal
A source file over the hard ceiling of 300 lines fails the lint group, so it is caught before review (found in the
DEF-001 review: an acceptance test file of 319 lines passed every check; ADR-008).

## Acceptance criteria
```gherkin
Scenario: A long file fails the lint group
  Given a Rust file under crates/ or importers/ with 301 lines
  When `scripts/check.sh --group lint` runs
  Then it fails naming the file and its line count

Scenario: Files at the ceiling pass
  Given every Rust file has at most 300 lines
  Then the lint group passes

Scenario: The project passes today
  When `scripts/check.sh` runs on the release branch
  Then all groups pass
```

## Constraints
- No exception goes above 300 lines (owner, 2026-10-11: "no, split it"). The lint group stays within its budget.

## Out of scope
- The soft limits (20 lines per function, 200 per file) stay a review matter.

## Testing notes
- Run the check on a temporary copy with a long file.

## Release notes
- The lint group fails a source file over 300 lines.

## Log
- 2026-10-11 Leader: created from the DEF-001 review (finding 1).
- 2026-10-11 Leader: scope widened to the wiki pages the librarian flagged (references batch @ 6e0c97a).
- 2026-10-11 Leader: dispatched on its branch @ 745b854.
- 2026-10-11 Leader: worker submission @ d95ab5f. Wiki lines (worker):
  Wiki: must-read wiki/pages/testing/README.md — the lint group runs with set -e and a `--locked` step hides every command after it, so the new check runs before the cargo steps.
  Wiki: must-read wiki/pages/development/rust.md — I added the file-length limits (200 soft, 300 hard, from .claude/rules/clean-code.md) and the check to its Style section, and check_file_size.py to its `covers:`.
  Wiki: read wiki/pages/architecture/README.md (model for the kernel dependency check script; no change needed)
  Wiki: updated wiki/pages/development/rust.md (Style: file length ceiling and its lint check; covers: adds scripts/lib/check_file_size.py)
  Wiki: updated wiki/pages/testing/README.md (lint group lists check_file_size.py)
  Wiki: updated docs/checks.md (lint row names check_file_size.py and what it reports)
- 2026-10-11 Leader: review round 1 — CHANGES REQUESTED: (blocking) rust.md copies clean-code rule 11 and the owner
  quote. Wiki lines (reviewer):
  Wiki: must-read wiki/pages/testing/README.md — the lint group lists its scripts in run order and has a 300 s budget (ADR-008); the new list line keeps that order (check_kernel_dependencies.py, then check_file_size.py, then cargo fmt).
  Wiki: must-read wiki/pages/development/rust.md — the Style section is where the lint tooling is described ("`cargo fmt` and clippy with warnings as errors: `scripts/lint.sh` checks"); the new bullet goes there.
  Wiki: read wiki/guidelines.md, wiki/pages/development/wiki.md, wiki/pages/development/README.md
  Wiki: also used .claude/rules/clean-code.md (rule 11 and Exceptions), to compare with the new rust.md bullet
  Wiki: missing — the `wiki` group does not check whether a wiki page copies `.claude/rules/`; only agent definitions are compared against rule lines
- 2026-10-11 Leader: worker resubmission @ 06a6f83 (all four findings fixed). Wiki lines (worker):
  Wiki: must-read wiki/pages/testing/README.md — the lint group stops at its first failure and `--locked` hides later steps, so the check still runs before the cargo steps.
  Wiki: must-read wiki/pages/development/rust.md — its Style section now names the check and links clean-code rule 11 instead of restating the limits.
  Wiki: also used wiki/pages/development/wiki.md ("Each fact once, linked elsewhere", cited in finding 1)
  Wiki: updated wiki/pages/development/rust.md (Style bullet reduced to the check and a link to clean-code rule 11)
  Wiki: updated docs/checks.md (lint row in run order)
- 2026-10-11 Leader: review round 2 — PASS. Wiki lines (reviewer):
  Wiki: must-read wiki/pages/testing/README.md — the lint group lists its scripts in run order and has a 300 s budget (ADR-008); the run order (check_kernel_dependencies.py, check_file_size.py, cargo fmt …) now matches docs/checks.md too.
  Wiki: must-read wiki/pages/development/rust.md — the Style section describes the lint tooling and now links clean-code rule 11 instead of restating it.
  Wiki: read wiki/guidelines.md, wiki/pages/development/wiki.md, wiki/pages/development/README.md
  Wiki: also used .claude/rules/clean-code.md (rule 11)
- 2026-10-11 Leader: merged into release/0.1; `scripts/check.sh` all groups pass.
