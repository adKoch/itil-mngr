---
id: TSK-056
title: "Lint: function length"
status: working
requirement: REQ-001
release: 0.3
branch: task/TSK-056-function-length-lint
depends_on: []
scope: [scripts/lint.sh, scripts/lib/**, docs/checks.md, wiki/pages/development/**]
wiki:
  - wiki/pages/testing/README.md   # check groups, their 300 s budget and what the lint group runs
  - wiki/pages/development/reviewing.md   # what reviewers check, which the lint takes over for function length
  - wiki/pages/development/wiki.md   # the wiki check shares scripts/lib/ with the lint; how a rule line is written
rounds: { review: 0/3, defect: 0/3 }
approved_by: owner (chat, 2026-11-18 — "release approved with all your suggestions", REL-v0.2.0-rc.1 decision 4)
---
## Must read
[worker, reviewer]
- wiki/pages/development/rust.md   # closest model: the file-size lint (what it counts, how it names a file); function limits are rule 1 of the clean-code rules
- wiki/pages/development/reviewing-probes.md   # how reviewers count a function's length by hand (from the `fn` line to the closing brace)

## Goal
`scripts/lint.sh` refuses a Rust function over 20 lines, or over 30 lines when it carries the exception comment,
so the rule no longer depends on reviewers (it was missed twice in 0.2, TSK-033).

## Acceptance criteria
```gherkin
Scenario: Too long
  Given a function of 21 lines without the exception comment
  When `scripts/lint.sh` runs
  Then it fails naming the file, the function, its line and its length

Scenario: The exception
  Given a function of 28 lines with the exception comment, and one of 31 lines with it
  Then the first passes and the second fails

Scenario: The code base today
  Then `scripts/check.sh --group lint` passes on release/0.3, or the plan lists each function it finds
```

## Constraints
- Lint group stays within its 5-minute budget (ADR-008). Runs through `nix develop` like the other checks.
- Counting (Leader decision 2026-11-18, as reviewers count by hand in development/reviewing-probes.md): from the
  `fn` line to its closing brace, every line counted (blank and comment lines too), test functions included.

## Out of scope
- Rewriting long functions found in code outside this task's scope: list them in the submission.

## Testing notes
- Run the lint on small sample files and on the repository.

## Release notes
- The lint checks function length.

## Log
- 2026-11-18 Leader: references set by the librarian @ 555ca9e.
- 2026-11-18 Leader: counting rule decided after the librarian's flag (Constraints).
- 2026-11-18 Leader: dispatched to the worker (wave 1), branch from release/0.3 @ 8cf0355.
- 2026-11-18 Leader: worker submission @ 4aa6fd6 (on release/0.3 @ 19f3d2c): 75 long functions today, put in a
  baseline file (AC 3 option "the plan lists each function"); test functions get 30 lines (clean-code rule 11).
  Wiki lines (worker):
  Wiki: must-read wiki/pages/development/rust.md — check_file_size.py walks crates/ and importers/ (skipping a package's target/) and names a file with its count; the new check reuses its rust_files() and follows the same output style.
  Wiki: must-read wiki/pages/development/reviewing-probes.md — reviewers count from the `fn` line to the closing brace with awk; the lint counts the same way, and the probe now covers only baseline functions.
  Wiki: read wiki/pages/testing/README.md, wiki/pages/development/reviewing.md, wiki/pages/development/wiki.md, docs/checks.md, .claude/rules/clean-code.md
  Wiki: updated wiki/pages/development/rust.md (the length check, exception comment form, baseline; covers: and reviewed:), wiki/pages/development/reviewing.md, wiki/pages/development/reviewing-probes.md, wiki/pages/testing/README.md (outside scope, ADR-012)
  Wiki: missing the form of the exception comment was not written down anywhere; now defined in development/rust.md
- 2026-11-18 Leader: sent to the reviewer (round 1).
