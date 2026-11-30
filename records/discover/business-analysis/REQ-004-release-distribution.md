---
id: REQ-004
title: Release distribution — GitHub releases with downloadable binaries and release notes
status: delivered
release: 0.3.1
approved_by: owner (chat, 2026-11-30 — "Approved")
---
# REQ-004 — Release distribution

## 1. Goal
Every version of `itil` becomes a GitHub release with binaries anyone with access can download and run, a checksum
file, and release notes a person can read. The notes are written once, in the repository, and the GitHub release
reuses them. Releasing stays owner-approved: nothing reaches `main` or a final tag without the owner's acceptance.

## 2. Scope
1. **Portable binaries.** A static Linux build of `itil` (musl, no `/nix/store` dependencies) for `x86_64-linux`
   and `aarch64-linux`, built through the Nix flake (ADR-002). It runs on a Linux machine without Nix. Each is
   packed as `itil-<version>-<target>.tar.gz`; one `SHA256SUMS` file covers them all. The binary's `itil --version`
   matches the tag.
2. **Release on tag push.** A GitHub Actions workflow runs when a `v*` tag is pushed: it builds the binaries with
   Nix, runs `scripts/check.sh`, and creates the GitHub release with the archives and `SHA256SUMS` attached. A failed
   check publishes nothing. The same steps can run locally through a script in `scripts/`, documented in `docs/`.
3. **Release candidates.** Tags `v<x.y.z>-rc.<n>` become GitHub **pre-releases**, so the owner can download and try
   the RC binary during acceptance. Final tags `v<x.y.z>` become normal releases.
4. **Release notes.** A `CHANGELOG.md` at the repository root, in Keep-a-Changelog form: one section per version
   (Added / Changed / Fixed, plus the important decisions and trade-offs), built from the tasks' "Release notes"
   lines and the RC record. It is written when the RC is cut. The GitHub release's text is that version's section
   (for an RC, the section of the version it is a candidate for). A tag whose version has no section fails the
   release.
5. **Past versions.** 0.1.0, 0.2.0 and 0.3.0 get changelog sections from their RC records and plans, and GitHub
   releases with binaries built from their tags. Their RC tags are not published.

## 3. Owner's answers (2026-11-30)
- Asked: "can we make it so that we have versioning with artifacts available for download on github with proper
  notes?"
- On the Leader's recommendations 1–6 (CI on tag push; static musl Linux x86_64 + aarch64 with SHA256SUMS;
  CHANGELOG.md as the single source of notes; RCs as pre-releases; backfill 0.1–0.3; repo stays private) and on
  running it as REQ-004 in 0.3.1: "Agree, draft it".

## 4. Assumptions (the owner may veto)
- The repository stays **private**: only the owner and collaborators can download. Making it public is a separate
  owner decision.
- Released as **0.3.1**: packaging only, `itil` behaves as in 0.3.0. The server, planned as REQ-004, becomes REQ-005.
- The Leader still writes the changelog section as part of the RC record step (CLAUDE.md "Releases and branches"
  gains one line for it — a rule change, approved with this requirement).
- No signing of binaries yet; checksums only.
- GitHub Actions minutes on a private repo are within the free allowance for a few releases a month.

## 5. Out
macOS and Windows builds, signed binaries or attestations, packages for distributions (deb, rpm, a Nix overlay or
cache), automatic version bumps, release notes generated from commit messages, publishing to crates.io, an
`itil self-update` command, CI on every push or pull request.
