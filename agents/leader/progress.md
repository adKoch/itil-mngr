# Leader progress — resume point

## 2026-10-11 — project set up, 0.1 planned
- Design conversation done; decisions ADR-001 … ADR-009 (ADR-009 Rust + SQLite + CLI, local only, supersedes
  ADR-001). REQ-001 approved by the owner ("All sound good, proceed").
- Scaffold on `main` (still the Python skeleton; TSK-001 replaces it). Private repo `adKoch/itil-mngr`.
- `release/0.1` cut; plan `records/transition/release-management/v0.1-plan.md`; M1 task items TSK-001 … TSK-006.

## In flight
- Merged: TSK-001, TSK-002, TSK-003, TSK-004 (1 review round each). TSK-005 in review round 1; TSK-006 next.
- Project agents (worker, reviewer, librarian) are run as general-purpose agents told to read their definition in
  `.claude/agents/`, because this session started before those files existed. A new session loads them natively.

## Next
1. Merge TSK-005 after review; then TSK-006 (last task of M1).
2. End of M1: write `.claude/agents/tester.md` (ADR-007), milestone test, librarian maintenance batch, plan M2.
3. M2 planning follow-ups from reviews: reserve the base record field names (state, title …) in the trait library
   and types (ADR-005 unique names; TSK-005 review); keep compiler-checked exhaustive error messages (sub-enums).

## Owner preferences (see also the playground's agents/leader/client-users.md)
- Designs in conversation; numbered questions with a recommendation first; assumptions to veto.
- Delegates details; asks only for expensive or irreversible choices. Watches token use.
- Prefers lightweight, standalone, local tools; central server and sync later.
