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

## 0.2 (2026-10-13) — RESUME HERE
REQ-002 approved; release/0.2; plan v0.2-plan.md (18 tasks; TSK-047 added from a TSK-039 Exception).
All 19 tasks merged (030–048, last TSK-048 @ ad9973d); milestone test PASS (tests merged 14ce48a). Working @ d102e77: final testing (tester, test/v0.2-final, brief scratchpad v02-final-brief.md) + librarian maintenance batch and release review.
Next: merge final-testing branch; relay librarian proposals/flags; then RC v0.2.0-rc.1 record with checklist (below) + trade-off: enforcing does not re-check stored values.
glossary `pack` entry (views travel too) → librarian;
M2 milestone test (tester; nit: cli_record_set_m3.rs:164 message says catalog order); librarian maintenance batch
(reviewer notes in agents/reviewer/, glossary "built-in trait", split metamodel/types-and-records.md and
storage/query.md (~600 words), cli/README.md index misses `related`, errors.md lacks view refusals, document
"built-in values count in searches when off", bounds counted after resolving); final testing; RC.
Briefs: scratchpad TSK-0nn-brief.md (task item minus Log).
RC checklist for the owner: pack categories (resolved = done?); 0.1 db cannot import new pack categories; a
function-length lint; `record list` default order = key order; stale = 14 days; coming up = planned window in 7 days
(not due); group queue = open, my groups, unassigned.
