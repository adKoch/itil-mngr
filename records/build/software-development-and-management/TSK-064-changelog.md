---
id: TSK-064
title: "Docs: CHANGELOG.md with the notes of 0.1.0, 0.2.0 and 0.3.0"
status: working
requirement: REQ-004
release: 0.3.1
branch: task/TSK-064-changelog
depends_on: []
scope: [CHANGELOG.md]
wiki:
  - wiki/pages/development/defects.md   # defects and fixed-defect records the entries trace to
rounds: { review: 0/3, defect: 0/3 }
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
