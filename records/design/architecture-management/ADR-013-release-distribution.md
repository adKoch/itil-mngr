---
id: ADR-013
title: Releases are published as GitHub releases from tags, with static binaries and CHANGELOG.md notes
status: accepted
date: 2026-11-30
approved_by: owner (chat, 2026-11-30 — "Agree, draft it", then "Approved" for REQ-004)
---
# ADR-013: Release distribution

## Context
Releases were tags on `main` only: no downloadable binary, no notes outside the RC records. The owner asked: "can we
make it so that we have versioning with artifacts available for download on github with proper notes?" The binary
`nix build` makes links into `/nix/store`, so it does not run on a Linux machine without Nix.

## Decision
1. **Static Linux binaries** (musl) for `x86_64-linux` and `aarch64-linux`, built through the Nix flake (ADR-002),
   packed as `itil-<version>-<target>.tar.gz` with one `SHA256SUMS`.
2. **GitHub Actions publishes on a `v*` tag push**, after `scripts/check.sh` passes; a local script in `scripts/`
   does the same steps. This is the project's first CI; it runs only for tags.
3. **`CHANGELOG.md` is the one source of release notes** (Keep-a-Changelog). The Leader writes a version's section
   with its RC; the GitHub release text is that section.
4. **RC tags are pre-releases**, final tags normal releases. `main` and final tags stay owner-approved.
5. 0.1.0–0.3.0 are backfilled. The repository stays private; signing is not done yet.

## Consequences
- The release step needs GitHub (Actions and the `gh` CLI); the tool itself stays local only (ADR-009).
- A tag without a changelog section fails to publish, so notes cannot be forgotten.

## Where it lives
REQ-004; CLAUDE.md ("Releases and branches"); `docs/` for the scripts and workflow.
