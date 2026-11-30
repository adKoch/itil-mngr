---
id: TSK-066
title: "Release CI: the tag run has room to build both binaries and publishes"
status: completed
requirement: REQ-004
release: 0.3.1
branch: task/TSK-066-ci-disk-space
depends_on: [TSK-063]
scope: [.github/workflows/release.yml, docs/release.md, wiki/pages/development/releasing.md, wiki/pages/development/releasing/**, wiki/pages/development/README.md]
wiki:
  - wiki/pages/development/rust.md   # toolchain only through the flake (ADR-002)
rounds: { review: 1/3, defect: 1/3 }
approved_by: owner (chat, 2026-11-30 — REQ-004 "Approved"; fix decided by the Leader within it)
---
## Must read
[worker, reviewer]
- wiki/pages/development/releasing.md   # the static packages, the cross build and its cost, the publish flow

## Goal
Pushing a `v*` tag publishes its GitHub release on a GitHub-hosted runner: the run no longer fails for lack of disk
space while building the aarch64 binary (REQ-004 §2.2; defect from the first real run, below).

## Acceptance criteria
```gherkin
Scenario: The tag run finishes
  Given a pushed tag v0.3.1-rc.N whose checks pass
  When the release workflow runs on a GitHub-hosted runner
  Then both static binaries are built and the pre-release is published with the archives, SHA256SUMS and notes

Scenario: Nothing else changes
  Then the release script's behaviour, the archives and the checks are as merged in TSK-063 and TSK-065
```

## Constraints
- GitHub-hosted runners only (no self-hosted machine); Nix for every build step (ADR-002); no new secrets.
- Do not push tags or publish anything to GitHub; the Leader pushes the next RC tag after review.
- releasing.md is at 596/600 words: if it needs more, split it (e.g. releasing/static-binaries.md and
  releasing/publishing.md) within the wiki's limits.

## Out of scope
- A build cache to make runs faster; macOS, Windows.

## Testing notes
- The fix is proven only by the next RC tag push (the Leader does it). Locally: measure the disk the two static builds
  need from an empty store (e.g. `du` of the new store paths) and compare it with the free space the workflow will
  have; `actionlint` the workflow (`nix run --inputs-from . nixpkgs#actionlint`).
- Defect (first real run, 2026-11-30, run 46468754553 on tag v0.3.1-rc.1, ubuntu-latest), Leader's summary of the log:
  checks passed (lint 70 s, test 3 min 28 s, wiki 2 s); x86_64 built in 4 min 50 s; while building
  `aarch64-unknown-linux-musl-rustc-1.95.0`: "error: write of 65536 bytes: No space left on device", then "error:
  the aarch64-linux build failed", exit 1. Nothing was published. The run also warned: "Node.js 20 is deprecated.
  The following actions target Node.js 20 but are being forced to run on Node.js 24: actions/checkout@v4."

## Release notes
- (none — part of the 0.3.1 release distribution)

## Log
- 2026-11-30 Leader: created from the failed first CI run of v0.3.1-rc.1 (defect round 1/3 against TSK-063's goal).
  References copied from TSK-063 (same files).
- 2026-11-30 Leader: dispatched to the worker, branch from release/0.3 @ e9984e3.
- 2026-11-30 Leader: worker submission @ 3a931bc: a "Free disk space" first step (removes preinstalled SDKs, prunes
  docker images, prints df before/after); checkout@v5. Estimate ~17–19 GB needed; runner free space not measured.
  Wiki lines (worker):
  Wiki: must-read wiki/pages/development/releasing.md — the binary cache lacks the cross Rust toolchain, so every CI run without a store cache builds it (that build is where the disk ran out)
  Wiki: also used wiki/pages/development/rust.md (toolchain only through the flake; no tool added to flake.nix, actionlint run through nix run)
  Wiki: updated wiki/pages/development/releasing.md (a release run needs about 20 GB of free disk; the workflow first removes the runner's preinstalled SDKs)
  Wiki: updated docs/release.md, "In CI" (the disk breakdown and the cleanup step)
- 2026-11-30 Leader: sent to the reviewer (round 1).
- 2026-11-30 Leader: review round 1 — PASS (runner image ubuntu-26.04 checked: docker present, removed paths real,
  gh stays on PATH). Nitpick: the runner's free disk is from memory → librarian replaces it with the rc.2 run's df.
  Wiki lines (reviewer):
  Wiki: must-read wiki/pages/development/releasing.md — the binary cache lacks the cross Rust toolchain, so a CI job without a store cache builds it every run; the defect hit exactly that build (aarch64-unknown-linux-musl-rustc), and the new bullet sits next to that line
  Wiki: read wiki/pages/development/reviewing.md (merge-tree check of the task branch against release/0.3)
  Wiki: also used wiki/pages/development/rust.md (toolchain only through the flake; actionlint run with nix run, flake unchanged)
  Wiki: missing — how to check a workflow step against the GitHub runner image's installed software (image readme through `gh api`); noted in /home/adam/projects/itil-mngr/agents/reviewer/ci-runner-image.md for the librarian
- 2026-11-30 Leader: merged into release/0.3; `scripts/check.sh` all groups pass.
