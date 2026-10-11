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
1. Review and merge TSK-012 and TSK-013; dispatch TSK-015; then the M2 milestone test and the librarian batch.
   TSK-013 merged. TSK-012 passed review; its merge (d18daf3) is the base of task/TSK-015-cli-cleanup (lint red
   until NotBuilt goes); TSK-015 worker dispatched — review it, then merge the branch (brings TSK-012 too).
   Follow-up task after TSK-013 merges (TSK-017): atomic multi-field `set` (storage), storage `list_records`,
   `--clear` of an unknown/empty field writes an event (kernel). Link events in `record history` = owner option.
2. M2 summary to the owner with "how to try it" commands; then plan M3 (ITIL pack in TOML, export/import,
   history and undo of a removal, the Markdown importer in `importers/`).

## Owner preferences (see also the playground's agents/leader/client-users.md)
- Designs in conversation; numbered questions with a recommendation first; assumptions to veto.
- Delegates details; asks only for expensive or irreversible choices. Watches token use.
- Prefers lightweight, standalone, local tools; central server and sync later.
