---
id: REL-v0.3.1-rc.2
release: 0.3.1
tag: v0.3.1-rc.2   # created locally at 57d8de6; not pushed until the owner says so
branch: release/0.3
requirement: REQ-004
status: accepted   # replaces REL-v0.3.1-rc.1
date: 2026-11-30
approved_by: owner (chat, 2026-11-30 — "Accept 0.3.1")
---
# Release candidate v0.3.1-rc.2 — release distribution

Same content as rc.1 (REL-v0.3.1-rc.1.md: summary, acceptance checklist, decisions and trade-offs), plus one fix:

- **TSK-066:** the first real CI run (rc.1) ran out of disk on the GitHub runner while building the aarch64 cross
  toolchain; nothing was published. The workflow now first removes the runner's preinstalled SDKs (printing free
  disk before and after) and uses actions/checkout@v5 (no Node 20 warning). Reviewed PASS; `scripts/check.sh` all
  groups pass at 57d8de6.
- Measured on rc.1's run: lint 70 s, test 3 min 28 s, wiki 2 s — within the 5-min budget on a cold runner.

Checklist: as rc.1, with `rc.2` in the names. Item 6 is pushing this tag.

## Decisions for you
1. **Push `v0.3.1-rc.2`** (recommended): the second real CI run. If it fails again, the fallback is publishing from
   this machine (`scripts/release.sh v0.3.1-rc.2 --publish`) and a follow-up for CI.
2. and 3. As in rc.1: backfill 0.1.0–0.3.0 by manual workflow runs after acceptance; accept 0.3.1.

## Approval
## Result of the publish (2026-11-30)
Owner: "Yes, push it". Run 46488955621 SUCCEEDED in 29 min and published the pre-release
https://github.com/adKoch/itil-mngr/releases/tag/v0.3.1-rc.2 (2 archives, ~3.2 MB each, and SHA256SUMS; notes = the
[0.3.1] section). Downloaded by the Leader: `sha256sum -c` OK for both; the x86_64 binary prints `itil 0.3.1`.
- Disk on ubuntu-26.04: 14 GB free before the cleanup, 44 GB after (the cleanup step took 80 s).
- Timings: lint 1 min 47 s, test 4 min 41 s (94 % of the 5-min budget — the next risk), wiki 2 s; x86_64 build
  6 min 45 s, aarch64 build ~13 min (cross toolchain).
- For the librarian: replace the remembered runner-disk figure in releasing.md and docs/release.md with these.
## Owner decision (2026-11-30)
"Accept 0.3.1". Decision 1 answered earlier ("Yes, push it"). Decision 2 (backfill by manual workflow runs after the
merge) taken as recommended, announced with the acceptance question.
- 2026-11-30 Released: v0.3.1 published by its tag run (21 min), marked Latest. Backfill by manual runs: v0.1.0,
  v0.2.0, v0.3.0 published (23–29 min each), each with its own checks passing and with --latest=false, so 0.3.1
  stays Latest. REQ-004 §2.5 done.
