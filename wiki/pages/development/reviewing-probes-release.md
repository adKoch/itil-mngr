---
covers: [scripts/release.sh, scripts/lib/release.sh, scripts/lib/release_notes.py, flake.nix, CHANGELOG.md]
reviewed: 2026-11-30
---
# Probes of release 0.3.1 reviews

Reviewer notes of 0.3.1, folded in here. It is description; `releasing.md` says how the release works.

## Static binaries
- `file` is not on the host path: `nix shell nixpkgs#file -c file -L <binary>`; `readelf -l` is in `nixpkgs#binutils`
  (grep it for `interp` to prove there is no interpreter; `ldd` cannot read the other architecture).
- Run without Nix: copy the binary out of `result` with `cp -L`, then mount it into
  `podman run --rm -v "$PWD/itil:/usr/local/bin/itil:ro" docker.io/library/alpine:latest sh -c ...`; `ls -d /nix`
  inside must fail.
- aarch64: `nix shell nixpkgs#qemu-user -c qemu-aarch64 <binary> --version`. That the native build ran the tests:
  `nix log <drv> | grep "test result"`.
- A first build in a fresh worktree path takes minutes (cross longer): start it in the background early.

## The release script
- Probe in a scratch clone with `git remote remove origin`, never in the main checkout: test tags must not reach the
  real repo. A stub `gh` first on PATH (a `#!/bin/sh` that appends `$*` to a log) shows the publish call.
- Fast error probes need no build: a tag with no CHANGELOG section, `--publish --skip-checks`, a missing tag, a
  non-`v` tag. The version mismatch: commit a CHANGELOG section for a new version, tag it, leave `Cargo.toml` alone.
- One step alone: a script that sets `REPO_ROOT`, sources `scripts/lib/common.sh` and `scripts/lib/release.sh`, sets
  `TAG`, `VERSION`, `PRERELEASE` and calls the step; point `RELEASE_NOTES` at a failing script to reach the
  `latest_flag` error. A full `--publish` run with the checks takes about 5 minutes.
- A run that fails before `build_archives` ends must leave no `dist/` or `notes.md`; after it they stay.

## The changelog
- A task's "Release notes" line can overstate what shipped (TSK-032 said scope could be enforced; it cannot). Check
  each Added line against the RC record's decisions and the code.
- The REL record's `date:` is when the RC was cut; the owner's acceptance date is in `approved_by:` and "Owner
  decision". No check group covers root Markdown: `awk 'length>120' CHANGELOG.md`.
