---
id: REL-v0.3.1-rc.1
release: 0.3.1
tag: v0.3.1-rc.1   # created locally at cd550da; NOT pushed — pushing it is the first real publish (decision 1)
branch: release/0.3
requirement: REQ-004
status: superseded   # by REL-v0.3.1-rc.2 (CI run failed, nothing published)
date: 2026-11-30
approved_by:
---
# Release candidate v0.3.1-rc.1 — release distribution

0.3.1 changes nothing in how `itil` behaves. It makes every version downloadable:
- **Static Linux binaries** for x86_64 and aarch64 that run without Nix, packed as
  `itil-<version>-<arch>-linux.tar.gz` with a `SHA256SUMS` file.
- **GitHub releases on tag push.** A GitHub Actions workflow runs when a `v*` tag is pushed. It runs the tag's
  checks, builds both binaries, and publishes the release with `CHANGELOG.md`'s section as its notes. `-rc.N` tags
  become pre-releases. `scripts/release.sh <tag>` does the same steps locally (`--publish` to publish).
- **`CHANGELOG.md`** with every version: 0.1.0, 0.2.0, 0.3.0 and now 0.3.1. Nothing is published without its section.

Tasks: TSK-062 (static binaries), TSK-064 (changelog), TSK-063 (release script and workflow), TSK-065 (review
follow-ups). 0 defects; final testing passed @ a988fac and added `crates/acceptance/tests/cli_v031_release.rs`.
`scripts/check.sh`: all groups pass at cd550da. A dry run, `scripts/release.sh v0.3.1-rc.1` without `--publish`,
built both archives (`sha256sum -c` OK) and the notes in 5 min.

## Acceptance checklist
| # | Check | How | Expected |
|---|---|---|---|
| 1 | Notes read well | Open `CHANGELOG.md` | Sections 0.3.1, 0.3.0, 0.2.0, 0.1.0, newest first, each with Added/Changed/Fixed and its decisions; nothing untrue |
| 2 | Local release dry run | `scripts/release.sh v0.3.1-rc.1 --out /tmp/rc1` | `dist/` has two archives and `SHA256SUMS`; `notes.md` is the [0.3.1] section |
| 3 | Checksums | `cd /tmp/rc1/dist && sha256sum -c SHA256SUMS` | Both `OK` |
| 4 | Runs without Nix | `tar xzf itil-0.3.1-rc.1-x86_64-linux.tar.gz`, then in a plain container (`podman run --rm -v $PWD:/w debian:stable-slim /w/itil-0.3.1-rc.1-x86_64-linux/itil --version`) | `itil 0.3.1` |
| 5 | No notes, no release | Tag a scratch commit `v9.9.9` and run step 2 for it | Error naming the missing `## [9.9.9]` section; nothing published (delete the tag after) |
| 6 | First publish (after decision 1) | Push `v0.3.1-rc.1`; watch Actions | A pre-release "itil 0.3.1-rc.1" with 2 archives, `SHA256SUMS` and the [0.3.1] notes |
| 7 | Download | From the release page, download the archive for your machine | Unpacks to `itil-<version>-<arch>-linux/itil`, which runs |

## Important decisions and trade-offs
- **Packaging only, 0.3.1.** No CLI change; the server moved to REQ-005.
- **The repository stays private.** Only you and collaborators can download.
- **Linux only, unsigned.** x86_64 and aarch64 musl static builds; checksums but no signatures.
- **Checks gate publishing.** The tag's own `scripts/check.sh` must pass, the changelog must have the version's
  section, and the binary must report the tag's version. A failed run leaves no prepared output.
- **Older versions are built with the current build recipe** from their own tagged source (they had no static
  build). Their checks are their own.
- **"Latest" is never wrong.** An older version or a candidate is published with `--latest=false`; if that cannot be
  decided, the run stops.
- **The notes are mine to write.** With each RC I write the version's section (new rule in CLAUDE.md, ADR-013).
- **CI is untried.** It runs for the first time when a tag is pushed. Two risks: (a) each check group has a 5-minute
  budget (ADR-008); locally they take under 2 min, but a cold GitHub runner with no cargo cache is slower and could
  exceed it, which blocks publishing; (b) the aarch64 cross toolchain is rebuilt every run (~10 min cold). The
  workflow allows 120 min. If (a) happens, the fallback is publishing from this machine with
  `scripts/release.sh <tag> --publish`, and a follow-up adds a build cache.
- `releasing.md` in the wiki is at its word limit; it will be split when next changed.

## Decisions for you
1. **Push `v0.3.1-rc.1` now** (recommended). This is the first real publish: a private pre-release on GitHub, and the
   CI's first run. It is how you get the RC binary to try (checklist 6–7).
2. **Backfill 0.1.0, 0.2.0, 0.3.0** (REQ-004 §2.5). Their tags are already on GitHub, so pushing does not trigger
   the workflow. Recommended: right after 0.3.1 is accepted and merged into `main`, run the workflow by hand for
   each tag (manual runs need the workflow on `main`). Alternative: publish them now from this machine with
   `scripts/release.sh v0.x.0 --publish`.
3. **Accept 0.3.1** after checking the list: I merge `release/0.3` into `main`, tag `v0.3.1` and push. That push
   publishes the final 0.3.1 release.

## Approval
## Result of the first publish (2026-11-30)
Owner: "Yes, push it". Tag pushed; run 46468754553 FAILED and published nothing. The checks passed well within budget
(lint 70 s, test 3 min 28 s, wiki 2 s), x86_64 built in 4 min 50 s, then the runner ran out of disk space while
compiling the aarch64 cross toolchain. The gate worked as designed. Leader decision: fix task TSK-066, then a new
candidate v0.3.1-rc.2 (a pushed tag keeps its old workflow file, so rc.1 cannot be rerun with the fix).
