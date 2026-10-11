# Leader progress — resume point

## 2026-10-11 — project set up, 0.1 planned
- Design conversation done; decisions ADR-001 … ADR-009 (ADR-009 Rust + SQLite + CLI, local only, supersedes
  ADR-001). REQ-001 approved by the owner ("All sound good, proceed").
- Scaffold on `main` (still the Python skeleton; TSK-001 replaces it). Private repo `adKoch/itil-mngr`.
- `release/0.1` cut; plan `records/transition/release-management/v0.1-plan.md`; M1 task items TSK-001 … TSK-006.

## In flight
- M1 complete (6 tasks, milestone test passed, maintenance batch). ADR-010 (record ids) and ADR-011 (five rules)
  accepted; M2 planned (TSK-007 … TSK-014), references set, ADR-011 rules in the wiki.
- M2 wave 1 dispatched: TSK-007, TSK-008, TSK-009, TSK-014 (each in an agent worktree). Wave 2 after them:
  TSK-010, TSK-011 (need 008, 009), TSK-012 (007, 009), TSK-013 (007, 008, 009).
- Agent worktrees start at an old commit: every dispatch tells the agent to `git reset --hard release/0.1` first.

## Next
1. Owner answers → ADR(s) for accepted rules; plan M2 (CLI: trait, type and record commands, relations, `--json`,
   JSON Schema) as task items; librarian references batch; dispatch.
2. M2 follow-ups from reviews: reserve base record field names; exhaustive error messages (sub-enums); record id
   change if the owner chooses it (migration 0003).
3. Librarian usage lesson: assign `architecture/README.md` and the matching `metamodel/*` or `storage/*` page to
   kernel and storage tasks.

## Owner preferences (see also the playground's agents/leader/client-users.md)
- Designs in conversation; numbered questions with a recommendation first; assumptions to veto.
- Delegates details; asks only for expensive or irreversible choices. Watches token use.
- Prefers lightweight, standalone, local tools; central server and sync later.
