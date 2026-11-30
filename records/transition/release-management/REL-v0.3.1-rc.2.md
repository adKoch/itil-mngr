---
id: REL-v0.3.1-rc.2
release: 0.3.1
tag: v0.3.1-rc.2   # created locally at 57d8de6; not pushed until the owner says so
branch: release/0.3
requirement: REQ-004
status: proposed   # replaces REL-v0.3.1-rc.1
date: 2026-11-30
approved_by:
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
