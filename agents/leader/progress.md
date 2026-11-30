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

## 0.2 — released 2026-11-18 (v0.2.0 on main @ 00f7448)
Owner: "release approved with all your suggestions" — RC decisions 1–6 accepted (REL-v0.2.0-rc.1.md); ADR-012 rule 4
(built-in values count in searches when off); v0.3-wiki-investigations.md D, E, F, G approved. 19 tasks, 0 defects.
Carried into 0.3 planning: a function-length lint task (owner-approved); TSK-wiki-D–G (librarian, at release start);
narrow the wiki check's stale listing for testing/README.md (in TSK-wiki-F); server, tokens and scope enforcement
(REQ-002 §5); a per-person dashboard if wanted (today it is per database).

## 2026-11-18 — REQ-003 resource reservation (approved, 0.3)
Owner asked for Jenkins-like resource reservation; answers recorded in REQ-003 §3. Drafted
records/discover/business-analysis/REQ-003-resource-reservation.md, APPROVED by the owner 2026-11-18 ("Approved").
0.2 accepted 2026-11-18. Next: write the 0.3 requirement scope with the owner (REQ-003 + server work), then plan 0.3. REQ-003 and AGENTS.md/.codex are uncommitted work from another session — left as found.

## 0.3 — planned 2026-11-18 — RESUME HERE
release/0.3 cut from main (v0.2.0); REQ-003 committed. Plan v0.3-plan.md: TSK-049…056 (M1 049–054 + 056 lint,
M2 055) plus librarian TSK-wiki-D/F/G. Server moved to a future REQ-004 / 0.4 (Leader decision, owner to confirm).
Owner: "Start 0.3" (2026-11-18). Librarian start batch DISPATCHED (D, F, G, then references 049–056); after it reports: wave 1
(049, 051, 056). Tests in 0.2 read the real clock: TSK-052 makes the CLI time fixable for tests.
- 2026-11-18 Librarian start batch done @ 555ca9e (D, F, G; references 049–056). Flags settled by the Leader @ 8cf0355
  (scopes of 053/054; TSK-056 counting rule). Rule proposal to the owner: wiki check that cli/README.md's command table
  matches the `Command` variants in cli.rs (would be a small task, scope scripts/lib/** — after TSK-056 merges).
- Wave 1 dispatched @ 19f3d2c: TSK-049, 051, 056 (worker, worktrees). Next: review each submission; then wave 2
  (050 after 049, 052 after 051, 054 after 049).
- 2026-11-18 M1 merged @ e2eb601: TSK-049, 050, 051, 052, 053, 054, 056, 057 (all checks pass). Tester M1 milestone
  test dispatched (brief: scratchpad m1-brief.md = Goal/AC/Testing notes/wiki/Must read only; branch test/v0.3-M1).
  Wave 4 dispatched: TSK-055 (reserve/release/extend) and TSK-058 (status text columns). Pending owner: rule
  proposal (wiki check of the CLI command table). RC trade-offs so far: ITIL_NOW; resources in `stale`; unreadable
  times exit 1; times printed as RFC 3339 in conflicts; follow-ups listed in the plan.
- 2026-11-18 All 10 tasks merged @ e658aa6 (049–058). Dispatched: tester M2 milestone + final testing (brief:
  scratchpad v03-final-brief.md; branch test/v0.3-final) and librarian maintenance batch. Then: librarian release
  review, version 0.3.0, tag v0.3.0-rc.1, RC record REL-v0.3.0-rc.1.md (trade-offs in v0.3-plan.md), owner acceptance.
- 2026-11-18 RC v0.3.0-rc.1 written and tagged; WAITING ON OWNER acceptance (REL-v0.3.0-rc.1.md, 5 decisions).
  On "accept": merge release/0.3 into main (--no-ff), tag v0.3.0, push; record answers verbatim in the RC record.
- 2026-11-18 Owner, on rc.1: times for people (DD.MM.YYYY HH:MM:SS, zeros hidden, --utc). Recommendations 1–6
  "agree, do it" → REQ-003 §6, TSK-059/060/061, rc.2. rc.1's other 5 decisions still open — ask again at rc.2.
- 2026-11-19 RC v0.3.0-rc.2 written and tagged (REL-v0.3.0-rc.2.md: 17-step checklist, 5 decisions carried from
  rc.1). WAITING ON OWNER. On "accept": merge release/0.3 into main (--no-ff), tag v0.3.0, push; record answers.

## 0.3 — released 2026-11-19 (v0.3.0 on main @ befaa50) — RESUME HERE
Owner: "Accept 0.3". REQ-003 (with §6) delivered in 13 tasks. Open for 0.4 planning (unanswered at the RC): server
as REQ-004; follow-ups list (REL-v0.3.0-rc.2 decision 2); rule proposals (count limits, .py file-size check, CLI
command-table check, covers: of process pages, lint on each merge); wiki tasks H–K (v0.4-wiki-investigations.md);
11 leftover untracked notes in agents/reviewer/ and agents/tester/test-plan-0.2.md.

## 2026-11-30 — REQ-004 release distribution (drafted, waiting on owner approval)
Owner asked for GitHub releases with downloadable artifacts and proper notes; agreed to the Leader's 6
recommendations ("Agree, draft it"). Drafted records/discover/business-analysis/REQ-004-release-distribution.md
(status proposed, release 0.3.1). Server renumbered to REQ-005. Repo has no .github/ yet; nix build output is not
portable (needs a static musl package). On approval: cut release/0.3.1 from main, plan ~3 tasks (static flake
package; release workflow + local script + docs; CHANGELOG.md with 0.1–0.3 backfill), librarian references, dispatch.
- 2026-11-30 TSK-064 merged @ aefea21.
- 2026-11-30 REQ-004 APPROVED ("Approved"). ADR-013; CLAUDE.md release-notes rule. release/0.3 fast-forwarded to main;
  plan v0.3.1-plan.md, TSK-062/063/064. Librarian references @ a7df79e (gap: releasing.md new, in scope).
  Wave 1 dispatched @ 2006fa5: TSK-062 (static binaries), TSK-064 (changelog). Next: review each; then TSK-063;
  then tester final testing, Leader writes [0.3.1] changelog section, bumps version, tags rc.1 — pushing tags
  publishes to GitHub: confirm with the owner first.
- 2026-11-30 All 0.3.1 tasks merged @ a988fac (TSK-062 static binaries, 064 changelog, 063 release script + workflow,
  065 follow-ups). Dispatched: tester final testing (brief scratchpad v031-final-brief.md, branch test/v0.3.1-final)
  and librarian maintenance batch + release review. Then: [0.3.1] CHANGELOG section, Cargo version 0.3.1, RC record
  REL-v0.3.1-rc.1.md, and ASK THE OWNER before pushing v0.3.1-rc.1 (first real CI run; watch the 5-min check budget
  on a cold runner) and before backfilling v0.1.0–v0.3.0 releases.
- 2026-11-30 v0.3.1 RELEASED (main @ da6e2e6, GitHub release Latest); 0.1.0–0.3.0 backfilled on GitHub. ctxm template itil@0.1.0 released in ~/projects/ctxm-templates (owner asked). itil NOT installed on this host (owner stopped the nix profile install).
- Open for 0.4: CI build cache (test group took 4m41s of 5 min on a cold runner); librarian: replace the remembered runner-disk figure in releasing.md / docs/release.md with the measured 14 GB → 44 GB; releasing.md at 597/600 words; server as REQ-005; earlier 0.4 items (follow-ups, rule proposals, wiki tasks H–K).
- 2026-11-30 Final testing PASS (0 defects), merged @ 0077ac8; librarian @ d51098d. Version 0.3.1 + CHANGELOG
  [0.3.1] @ cd550da; tag v0.3.1-rc.1 created LOCALLY ONLY (not pushed). RC record REL-v0.3.1-rc.1.md — WAITING ON
  OWNER: (1) push the rc tag (first CI run), (2) backfill 0.1–0.3 after acceptance via manual workflow runs,
  (3) accept → merge to main, tag v0.3.1, push. CHANGELOG [0.3.1] date = 2026-11-30; fix if accepted later.
