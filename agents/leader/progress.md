# Leader progress — resume point

## 2026-10-11 — project set up, 0.1 planned
- Design conversation done; decisions ADR-001 … ADR-009 (ADR-009 Rust + SQLite + CLI, local only, supersedes
  ADR-001). REQ-001 approved by the owner ("All sound good, proceed").
- Scaffold on `main` (still the Python skeleton; TSK-001 replaces it). Private repo `adKoch/itil-mngr`.
- `release/0.1` cut; plan `records/transition/release-management/v0.1-plan.md`; M1 task items TSK-001 … TSK-006.

## In flight
- M1 complete. M2 merged: TSK-007, 008, 009, 010, 011, 014, 016. In flight: TSK-012 (records) and TSK-013 (links),
  resumed 2026-10-11 after a usage-limit stop (uncommitted work kept in their worktrees). Then TSK-015 (cli
  clean-up), the M2 milestone test (tester, through the `itil` binary), librarian maintenance batch.
- The project agents (worker, reviewer, librarian, tester) load natively in new sessions; dispatch them by type.
- Agent worktrees start at an old commit: every dispatch tells the agent to `git reset --hard release/0.1` first.
- Merging parallel cli tasks: expect conflicts in Cargo.toml/Cargo.lock, crates/cli/tests/command_groups.rs and
  wiki/pages/cli/README.md — keep both sides, regenerate the lock (`cargo generate-lockfile --offline`).

## Next
1. M2 DONE @ 22619a7. M3 planned (release plan; TSK-017…024). M3 tasks 017–027 all merged @ 8fcadd9; librarian M3 batch @ f96aa54; tester M3 milestone test running (branch test/M3, brief scratchpad m3-brief.md);
   briefs in scratchpad TSK-0nn-brief.md = item without Log. For the owner at the RC: pack choices beyond the approved list (release plan TSK-024), no title change in 0.1 (TSK-027), whether lint should check the 200-line soft limit and its markers. YAML crate for TSK-023 approved (serde_norway, ADR-009).
2. After M3: milestone test, librarian batch, final testing, RC record, owner acceptance.

## Owner preferences (see also the playground's agents/leader/client-users.md)
- Designs in conversation; numbered questions with a recommendation first; assumptions to veto.
- Delegates details; asks only for expensive or irreversible choices. Watches token use.
- Prefers lightweight, standalone, local tools; central server and sync later.

## Waiting on the owner (2026-10-11, librarian M2 batch @ dcf26fa)
Rule proposals 1–3 APPROVED → ADR-012 (worker.md, reviewer.md, CLAUDE.md).
Proposal 4 decided by the Leader → TSK-017: clearing an unknown field is refused, clearing an empty field logs nothing.

## Final testing (2026-10-12)
Passed, no defect; tests merged @ 6888a89. Owner chose 1a–4a → TSK-028 (importer: lenient lines, title fallback,
status→state) and TSK-029 (record set --title/--description/--tag/--untag), both working @ e0310da. After they
merge: tester re-runs the playground import (read-only) and a short checkpoint; then RC tag v0.1.0-rc.1 and the RC
record (checklist incl. pack choices, lint soft limit question, v0.2-wiki-investigations.md).
