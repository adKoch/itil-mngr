---
id: TSK-063
title: "Release: publish a GitHub release with archives, checksums and notes from a tag"
status: completed
requirement: REQ-004
release: 0.3.1
branch: task/TSK-063-publish-release
depends_on: [TSK-062]
scope: [scripts/release.sh, scripts/lib/release*, .github/workflows/release.yml, docs/release.md, docs/scripts.md, wiki/pages/development/releasing.md, wiki/pages/development/README.md, README.md (only its docs index line)]
wiki:
  - wiki/pages/development/records.md   # RC records and release plan names (REL-, v<x.y>-plan.md)
  - wiki/pages/development/defects.md   # release acceptance flow the workflow serves
  - wiki/pages/development/wiki.md   # releasing.md (in scope) is a new page: how to write it
rounds: { review: 1/3, defect: 0/3 }
approved_by: owner (chat, 2026-11-30 — REQ-004 "Approved")
---
## Must read
[worker, reviewer]
- wiki/pages/development/releasing.md   # the static packages TSK-062 built: their names, the cross build, its cost
- wiki/pages/development/rust.md   # Toolchain and Nix-only rule (ADR-002); lint group covers scripts (shellcheck, ruff) with the 5-minute budget

## Goal
Pushing a `v*` tag publishes a GitHub release of that version with the static binaries packed, a `SHA256SUMS`, and
the version's section of `CHANGELOG.md` as its text; the same steps run locally from a script (REQ-004 §2.2–2.5).

## Acceptance criteria
```gherkin
Scenario: The release is prepared
  Given a tag v0.3.1 and a CHANGELOG.md section "## [0.3.1] - <date>"
  When the release is prepared locally without publishing
  Then there are itil-0.3.1-x86_64-linux.tar.gz and itil-0.3.1-aarch64-linux.tar.gz, a SHA256SUMS that
  `sha256sum -c` accepts, and a notes file holding exactly that section's body

Scenario: Candidates are pre-releases
  Given a tag v0.3.1-rc.1
  Then the release is marked a pre-release, its notes are the [0.3.1] section, and the archives are named for 0.3.1-rc.1

Scenario: No notes, no release
  Given a tag whose version has no CHANGELOG.md section, or whose version differs from the binary's
  Then nothing is published and the step fails, naming the reason

Scenario: Checks gate publishing
  Given `scripts/check.sh` fails at the tagged commit
  Then nothing is published

Scenario: Earlier versions
  Given the tag v0.2.0, whose source has no static build of its own
  When its release is prepared
  Then archives of itil 0.2.0 are made, and the notes are the [0.2.0] section of the current CHANGELOG.md
```

## Constraints
- CI runs only on `v*` tag pushes (plus a manual run for an existing tag); it uses Nix for every build step
  (ADR-002). Publishing uses GitHub's own token in CI and `gh` locally; no other secrets.
- Changelog headings have the form `## [x.y.z] - YYYY-MM-DD`, newest first (Keep-a-Changelog).
- Scripts pass the lint group (shellcheck, ruff); each check group stays within 5 minutes (ADR-008).
- Do not push tags or publish anything to GitHub; the Leader does that at the RC.
- Keep releasing.md true: its `ldd` line holds only for the native-arch binary (from the TSK-062 review).

## Out of scope
- Writing CHANGELOG.md content (TSK-064); signing; CI on pushes or pull requests.

## Testing notes
- Run the local script in its no-publish mode against v0.3.0 and a test tag on a scratch branch, with a scratch
  CHANGELOG; check the archives unpack to a working `itil`, and the notes text. `actionlint` on the workflow if
  available in the flake.
- The first aarch64 build compiles a cross toolchain (~10 min on 16 cores); note what a CI run costs.

## Release notes
- Each version is published as a GitHub release with binaries, SHA256SUMS and notes; candidates as pre-releases.

## Log
- 2026-11-30 Leader: references set by the librarian @ a7df79e.
- 2026-11-30 Leader: scope adds wiki/pages/development/README.md (librarian gap: the new releasing.md needs a line there).
- 2026-11-30 Leader: after TSK-062: scope adds README.md (docs index), Must read adds releasing.md, constraint on
  its ldd line and a testing note on the cross-toolchain cost (from the TSK-062 submission and review).
- 2026-11-30 Leader: dispatched to the worker (wave 2), branch from release/0.3 @ 4c6995f.
- 2026-11-30 Leader: worker submission @ e6d18f7 (on release/0.3 @ c51f83f): scripts/release.sh <tag>
  [--publish|--skip-checks]; workflow on v* tags and by hand; older tags get the current flake; --latest=false for
  candidates and older versions. Risks named: CI check groups may exceed the 5-min budget on a fresh runner; aarch64
  toolchain rebuilt every CI run; release_notes_tests.py in no check group (groups.sh out of scope). Wiki lines (worker):
  Wiki: must-read wiki/pages/development/releasing.md — the package names itil-static-{x86_64,aarch64}-linux and that only the native build's tests run; I corrected its `ldd` line to hold only for the machine's own architecture
  Wiki: must-read wiki/pages/development/rust.md — the lint group runs shellcheck -x over scripts/**/*.sh and ruff over scripts/ (line length 100), which the new scripts pass
  Wiki: read wiki/pages/development/wiki.md
  Wiki: updated wiki/pages/development/releasing.md (Publishing section, covers: extended, ldd line corrected), wiki/pages/development/README.md (releasing.md row)
  Wiki: missing nothing in the wiki says how to run a tool that is not in the flake (actionlint) without changing the flake; I added it to releasing.md
- 2026-11-30 Leader: sent to the reviewer (round 1).
- 2026-11-30 Leader: review round 1 — PASS. Non-blocking: (1) CI check groups may exceed 5 min on a cold runner —
  watch the first RC push; (2) release_notes_tests.py in no group; (3–5) step-down order, leftovers in the output
  folder after a failure, a swallowed error choosing --latest → follow-up TSK-065. Wiki lines (reviewer):
  Wiki: must-read wiki/pages/development/releasing.md — only the native static build runs the cli tests and can be run here; that is why `check_binary_version` checks only the binary for `uname -m`, and the corrected `ldd` line is now true.
  Wiki: must-read wiki/pages/development/rust.md — the lint group covers scripts with shellcheck -x and ruff; the new .sh and .py files pass it (lint group passed).
  Wiki: read wiki/pages/development/reviewing.md (python3 is not on the host path, so I ran the tests through `nix develop -c`), wiki/pages/development/wiki.md
  Wiki: also used .claude/rules/clean-code.md (step-down order, file and function limits for scripts/**)
  Wiki: missing how to probe a publishing script safely (a scratch clone with no remote and a stub `gh` first on PATH); written to agents/reviewer/release-script-probes.md
- 2026-11-30 Leader: merged into release/0.3 (29dabb9); `scripts/check.sh` all groups pass.
- 2026-11-30 Leader: first real CI run (v0.3.1-rc.1, run 46468754553) failed: runner out of disk building the aarch64 cross rustc; checks passed within budget; nothing published. Fix task TSK-066 (defect round 1/3).
