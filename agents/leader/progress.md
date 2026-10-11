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
1. M2 DONE @ 22619a7. M3 planned (release plan; TSK-017…024). Wave 1 working: TSK-017, 018, 019 (branches
   cut @ 745b854; briefs in scratchpad TSK-0nn-brief.md = item without Log). Wave 2: 020 (after 017), 022 (after
   017), 024 (after 019); wave 3: 021, 023 (after 024). Owner question open: YAML crate for TSK-023 (serde_norway).
   `--clear` of an unknown/empty field writes an event (kernel). Link events in `record history` = owner option.
2. M2 summary to the owner with "how to try it" commands; then plan M3 (ITIL pack in TOML, export/import,
   history and undo of a removal, the Markdown importer in `importers/`).

## Owner preferences (see also the playground's agents/leader/client-users.md)
- Designs in conversation; numbered questions with a recommendation first; assumptions to veto.
- Delegates details; asks only for expensive or irreversible choices. Watches token use.
- Prefers lightweight, standalone, local tools; central server and sync later.

## Waiting on the owner (2026-10-11, librarian M2 batch @ dcf26fa)
Rule proposals 1–3 APPROVED → ADR-012 (worker.md, reviewer.md, CLAUDE.md).
Proposal 4 decided by the Leader → TSK-017: clearing an unknown field is refused, clearing an empty field logs nothing.
