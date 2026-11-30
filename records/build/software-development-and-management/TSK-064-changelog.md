---
id: TSK-064
title: "Docs: CHANGELOG.md with the notes of 0.1.0, 0.2.0 and 0.3.0"
status: completed
requirement: REQ-004
release: 0.3.1
branch: task/TSK-064-changelog
depends_on: []
scope: [CHANGELOG.md]
wiki:
  - wiki/pages/development/defects.md   # defects and fixed-defect records the entries trace to
rounds: { review: 2/3, defect: 0/3 }
approved_by: owner (chat, 2026-11-30 — REQ-004 "Approved")
---
## Must read
[worker, reviewer]
- wiki/pages/development/records.md   # Record folders and IDs: the sources the changelog is written from

## Goal
A `CHANGELOG.md` a user can read to learn what each released version added, changed and fixed, and which important
decisions and trade-offs it made, for 0.1.0, 0.2.0 and 0.3.0 (REQ-004 §2.4–2.5).

## Acceptance criteria
```gherkin
Scenario: One section per version
  Then CHANGELOG.md has "## [0.3.0] - 2026-11-19", "## [0.2.0] - 2026-11-18" and "## [0.1.0] - 2026-10-12",
  newest first, in Keep-a-Changelog form (Added / Changed / Fixed, as they apply)

Scenario: True to the records
  Then every entry traces to a task's "Release notes" line, a fixed defect, or a decision in that version's RC
  record or plan, and names commands as a user types them

Scenario: Decisions
  Then each section ends with the important decisions and trade-offs the owner accepted at that RC, in a few lines
```

## Constraints
- Sources: records/transition/release-management/ (plans, REL- records), the task items in
  records/build/software-development-and-management/, defects in records/build/service-validation-and-testing/.
- No section for 0.3.1 (the Leader writes it with the RC); no internal process detail (agents, rounds, wiki).

## Out of scope
- Scripts reading the file (TSK-063).

## Testing notes
- Compare each section with its REL- record's checklist and the plan's task list.

## Release notes
- CHANGELOG.md with the notes of every release.

## Log
- 2026-11-30 Leader: references set by the librarian @ a7df79e.
- 2026-11-30 Leader: dispatched to the worker (wave 1), branch from release/0.3 @ 2006fa5.
- 2026-11-30 Leader: worker submission @ e0fac13 (on release/0.3 @ 2006fa5): CHANGELOG.md with 0.3.0, 0.2.0 (dated
  at acceptance), 0.1.0; decisions last in each section; internal items left out. Wiki lines (worker):
  Wiki: must-read wiki/pages/development/records.md — RC records are `REL-v<x.y.z>-rc.<n>` and the plan is `v<x.y>-plan.md` in `records/transition/release-management/`; defects are DEF- in `build/service-validation-and-testing/`. These were the sources I read.
  Wiki: read wiki/pages/cli/README.md (command table, to name commands as a user types them)
  Wiki: missing none — no wiki page describes the changelog, and this change makes no page untrue; how the release scripts read CHANGELOG.md belongs to TSK-063
- 2026-11-30 Leader: sent to the reviewer (round 1).
- 2026-11-30 Leader: review round 1 — CHANGES REQUESTED: (1, blocking) 0.2.0 says scope can be enforced; it cannot.
  (2, nitpick) "new" field names. Wiki lines (reviewer):
  Wiki: must-read wiki/pages/development/records.md — RC records are `REL-v<x.y.z>-rc.<n>` and plans `v<x.y>-plan.md` in records/transition/release-management/, defects DEF- in build/service-validation-and-testing/; I checked the entries against those files.
  Wiki: read wiki/pages/development/reviewing.md (no check group covers root Markdown; merge-tree probe)
  Wiki: also used wiki/pages/glossary/find.md, wiki/pages/metamodel/builtin-traits/README.md (scope cannot be enforced)
  Wiki: missing none
  Note for the librarian: agents/reviewer/changelog-review-probes.md
- 2026-11-30 Leader: findings sent to the worker (review round 1/3).
- 2026-11-30 Leader: worker submission @ 11b4213 (round 1 fixes: scope off/on only; "New field names"). Wiki lines
  (worker): as in the first submission (records.md, cli/README.md read; missing none).
- 2026-11-30 Leader: sent to the reviewer (round 2).
- 2026-11-30 Leader: review round 2 — PASS. Wiki lines (reviewer):
  Wiki: must-read wiki/pages/development/records.md (RC records `REL-v<x.y.z>-rc.<n>` and plans `v<x.y>-plan.md` live in records/transition/release-management/; I checked the corrected entries against REL-v0.2.0-rc.1 there)
  Wiki: read wiki/pages/development/reviewing.md (merge-tree probe)
  Wiki: also used wiki/pages/glossary/find.md (scope cannot be enforced)
  Wiki: missing none
- 2026-11-30 Leader: merged into release/0.3 (aefea21); `scripts/check.sh` all groups pass.
