---
id: TSK-065
title: "Release: follow-ups from the TSK-063 review"
status: completed
requirement: REQ-004
release: 0.3.1
branch: task/TSK-065-release-script-follow-ups
depends_on: [TSK-063]
scope: [scripts/lib/groups.sh (only the line running release_notes_tests.py), scripts/lib/release.sh, scripts/lib/release_notes.py, scripts/lib/release_notes_tests.py, docs/release.md, wiki/pages/development/releasing.md]
wiki:
  - wiki/pages/development/rust.md   # the lint group: shellcheck, ruff, the Python tests it runs
rounds: { review: 1/3, defect: 0/3 }
approved_by: owner (chat, 2026-11-30 — REQ-004 "Approved"; follow-up decided by the Leader within it)
---
## Must read
[worker, reviewer]
- wiki/pages/development/releasing.md   # how the release script runs and what it publishes

## Goal
The release-notes tests run with the checks, and a failed release run neither leaves output that looks prepared nor
silently picks the wrong "latest" flag (TSK-063 review findings 2–5, verbatim below).

## Acceptance criteria
```gherkin
Scenario: Notes tests are checked
  When `scripts/check.sh --group lint` runs
  Then release_notes_tests.py runs in it, and a failing test fails the group

Scenario: A failed run leaves nothing that looks prepared
  Given a release run that fails after it started writing output (e.g. a missing CHANGELOG section, a version mismatch)
  Then the output folder holds no dist/ archives or notes.md from that run

Scenario: The latest flag is never guessed
  Given deciding whether the version is the highest release tag fails
  Then the run stops with an error before publishing, instead of publishing with --latest=false
```

## Constraints
- release.sh in step-down order (.claude/rules/clean-code.md rule 3). Behaviour otherwise as merged in TSK-063.
- Do not push tags or publish anything to GitHub.

## Out of scope
- CI run time and caching (watched at the first RC push).

## Testing notes
- Scratch clone with no remote and a stub `gh` first on PATH (see agents/reviewer/release-script-probes.md).
- Review findings (TSK-063 round 1, verbatim):
  2. suggestion (non-blocking): scripts/lib/release_notes_tests.py — No check group runs these tests, as releasing.md says. A follow-up task with scripts/lib/groups.sh in scope could add them to the lint group, as `check_function_length_tests.py` already is.
  3. nitpick (non-blocking): scripts/lib/release.sh — The functions are not quite in step-down order (rule 3). `run_checks` is defined before `prepare_source` but called after it, and `export_source` and `check_source_version` (called by `prepare_source`) come after `build_archives`.
  4. nitpick (non-blocking): scripts/lib/release.sh:20-22 `prepare_workspace` — A run that fails after this point leaves an empty `dist/` and an empty or partial `notes.md` in the output folder. Nothing is published, but the leftovers can look like a prepared release.
  5. nitpick (non-blocking): scripts/lib/release.sh `publish_release` — If `release_notes.py latest` fails inside `[[ "$(…)" == yes ]]`, the error is swallowed and the release is quietly marked `--latest=false`. The worst outcome is the wrong "latest" flag.

## Release notes
- (none — internal)

## Log
- 2026-11-30 Leader: created from the TSK-063 review's non-blocking findings 2–5 (Leader decision within REQ-004).
  References set by the Leader from TSK-063's (same files).
- 2026-11-30 Leader: dispatched to the worker, branch from release/0.3 @ a29f2f6.
- 2026-11-30 Leader: worker submission @ 2f55343: notes tests in lint; EXIT trap removes dist/ and notes.md until
  build_archives sets PREPARED=yes; latest_flag dies instead of guessing; step-down order. Out of scope, now
  incomplete: docs/checks.md lint row (Leader adds it with the RC docs). Wiki lines (worker):
  Wiki: must-read wiki/pages/development/releasing.md — the helpers are in scripts/lib/release.sh, and --latest=false is passed for a version lower than the highest release tag; I kept that behaviour and made it stop instead of guessing
  Wiki: also used wiki/pages/development/rust.md (the lint group runs check_function_length_tests.py before its checker; I put the notes tests next to it)
  Wiki: also used agents/reviewer/release-script-probes.md (scratch clone and stub gh method)
  Wiki: updated wiki/pages/development/releasing.md (the lint group runs release_notes_tests.py; a failed run removes dist/ and notes.md until build_archives sets PREPARED=yes; if latest cannot be decided, the run stops before gh)
- 2026-11-30 Leader: sent to the reviewer (round 1).
- 2026-11-30 Leader: review round 1 — PASS. Non-blocking: docs/checks.md lint row (Leader adds it), header comments
  on remove_output/finish_run (nitpick, left). Wiki lines (reviewer):
  Wiki: must-read wiki/pages/development/releasing.md — GitHub marks a new release latest by default, and the script passes --latest=false for a version lower than the highest release tag. I checked that this still holds (v0.3.0 and the rc get --latest=false, v9.9.8 gets --latest) and that a failure to decide now stops the run before gh.
  Wiki: read wiki/pages/development/reviewing.md (python3 only via nix develop), wiki/pages/development/rust.md (lint group contents)
  Wiki: also used agents/reviewer/release-script-probes.md (scratch clone, stub gh). I updated it: a failed run no longer leaves output, and one step can be probed by sourcing the lib.
  Wiki: missing docs/checks.md lint row does not list release_notes_tests.py (out of this task's scope)
- 2026-11-30 Leader: merged into release/0.3 (5f1db67); docs/checks.md lint row updated by the Leader; `scripts/check.sh` all groups pass.
