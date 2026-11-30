---
id: TSK-062
title: "Build: static Linux binaries of itil from the flake"
status: completed
requirement: REQ-004
release: 0.3.1
branch: task/TSK-062-static-binaries
depends_on: []
scope: [flake.nix, flake.lock, docs/setup.md, docs/release.md, wiki/pages/development/releasing.md, wiki/pages/development/README.md]
wiki:
  - wiki/pages/development/records.md   # IDs, release records and the Log; releasing.md (in scope) does not exist yet
  - wiki/pages/development/defects.md   # how a release is tested and accepted (RC, checkpoints)
rounds: { review: 1/3, defect: 0/3 }
approved_by: owner (chat, 2026-11-30 — REQ-004 "Approved")
---
## Must read
[worker, reviewer]
- wiki/pages/development/rust.md   # Toolchain: everything comes from flake.nix, `nix build` runs the tests (ADR-002); the page the flake change must keep true

## Goal
The flake builds an `itil` binary for `x86_64-linux` and one for `aarch64-linux` that run on a Linux machine
without Nix, so they can be downloaded from a release (REQ-004 §2.1).

## Acceptance criteria
```gherkin
Scenario: x86_64 runs without Nix
  Given the static x86_64 build from the flake
  When it is run in a plain Linux container without /nix (e.g. debian or alpine)
  Then `itil --version` prints "itil 0.3.0" and `itil db init` then `itil status` work on a new file

Scenario: aarch64 is built too
  Given an x86_64-linux machine
  When the aarch64 build is made
  Then it is a statically linked aarch64 ELF executable (no interpreter, no /nix/store paths)

Scenario: The usual build is unchanged
  Then `nix build` still gives ./result/bin/itil, and `scripts/check.sh` passes
```

## Constraints
- Toolchain only through the flake (ADR-002); SQLite stays compiled in (ADR-009). No new Rust dependencies.
- Both builds must be possible on an x86_64-linux GitHub-hosted runner.

## Out of scope
- Archives, checksums, publishing and CI (TSK-063); macOS and Windows.

## Testing notes
- `file` and `ldd` on the binaries; run the x86_64 one in a container or chroot without Nix; the aarch64 one under
  qemu-user if available.

## Release notes
- Static Linux binaries for x86_64 and aarch64.

## Log
- 2026-11-30 Leader: references set by the librarian @ a7df79e.
- 2026-11-30 Leader: scope adds wiki/pages/development/README.md (librarian gap: the new releasing.md needs a line there).
- 2026-11-30 Leader: dispatched to the worker (wave 1), branch from release/0.3 @ 2006fa5.
- 2026-11-30 Leader: worker submission @ 25b5edd (on release/0.3 @ 2006fa5): packages itil-static-x86_64-linux and
  itil-static-aarch64-linux (pkgsStatic / pkgsCross musl); x86_64 run in alpine and debian, aarch64 under qemu.
  Cross toolchain not cached: ~10 min first aarch64 build (CI cost for TSK-063). Root README docs index out of scope.
  Wiki lines (worker):
  Wiki: must-read wiki/pages/development/rust.md — everything comes from flake.nix and `nix build` installs result/bin/itil and runs the cli tests; the default package keeps both, and the native static build runs the same tests
  Wiki: read wiki/pages/development/records.md, wiki/pages/development/README.md, wiki/guidelines.md
  Wiki: created wiki/pages/development/releasing.md — how the static packages are built: the single builder, pkgsStatic/pkgsCross, tests skipped in the cross build, how to check for no /nix/store paths, cost of the cross toolchain
  Wiki: updated wiki/pages/development/README.md — index line for releasing.md
- 2026-11-30 Leader: sent to the reviewer (round 1).
- 2026-11-30 Leader: review round 1 — PASS. Nitpick (releasing.md:22, ldd on the aarch64 binary) and the README.md
  docs-index note go to TSK-063 (scope adds README.md). Wiki lines (reviewer):
  Wiki: must-read wiki/pages/development/rust.md — `nix build` installs result/bin/itil and runs the cli tests. The default package still does both, and the native static build runs the same tests (checked in `nix log`).
  Wiki: read wiki/pages/development/reviewing.md, wiki/guidelines.md, records/discover/business-analysis/REQ-004-release-distribution.md
  Wiki: also used wiki/pages/development/releasing.md (new, under review)
  Wiki: missing — a probe page for building and checking static/cross binaries. I left notes in /home/adam/projects/itil-mngr/agents/reviewer/static-binary-probes.md
- 2026-11-30 Leader: merged into release/0.3 (aef0251); `scripts/check.sh` all groups pass.
