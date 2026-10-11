# Leader progress — resume point

## 2026-10-11 — project set up, 0.1 planned
- Design conversation done; decisions ADR-001 … ADR-009 (ADR-009 Rust + SQLite + CLI, local only, supersedes
  ADR-001). REQ-001 approved by the owner ("All sound good, proceed").
- Scaffold on `main` (still the Python skeleton; TSK-001 replaces it). Private repo `adKoch/itil-mngr`.
- `release/0.1` cut; plan `records/transition/release-management/v0.1-plan.md`; M1 task items TSK-001 … TSK-006.

## In flight
- M1 complete: TSK-001 … TSK-006 merged (1 review round each); milestone test passed (53 acceptance tests,
  no defects); librarian maintenance batch @ b57fa7e.
- Waiting on the owner: record id scheme (opaque id + key, recommended), librarian rule proposals (domain layout,
  wiki line width, kernel default features, unknown keys refused, write/read symmetry).
- Project agents are run as general-purpose agents told to read their definition in `.claude/agents/`, because this
  session started before those files existed. A new session loads them natively.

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
