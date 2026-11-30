---
id: TSK-065
title: "Release: follow-ups from the TSK-063 review"
status: working
requirement: REQ-004
release: 0.3.1
branch: task/TSK-065-release-script-follow-ups
depends_on: [TSK-063]
scope: [scripts/lib/groups.sh (only the line running release_notes_tests.py), scripts/lib/release.sh, scripts/lib/release_notes.py, scripts/lib/release_notes_tests.py, docs/release.md, wiki/pages/development/releasing.md]
wiki:
  - wiki/pages/development/rust.md   # the lint group: shellcheck, ruff, the Python tests it runs
rounds: { review: 0/3, defect: 0/3 }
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
