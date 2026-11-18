---
covers: [records/build/service-validation-and-testing/**, .claude/agents/tester.md, crates/acceptance/**]
reviewed: 2026-11-18
---
# Defects, fix tasks and tester checkpoints

## Testing in a release
- After a milestone's merges the tester runs a **milestone test**: one black-box test per Gherkin scenario of the
  milestone's tasks, against the requirement (`../testing/acceptance.md`).
- When the release scope is done it runs **final testing**: a scope review of its tests, a test plan in
  `agents/tester/test-plan-<x.y>.md` (parts ordered by risk), then the parts.
- A **checkpoint** is a point of the test plan where the tester stops, returns the defects found so far, and goes
  on once the Leader answers. Defects fixed in the meantime are retested at the next checkpoint. The release is not
  tested when the plan is done and a defect is open.

## A defect
- The tester returns `Defect: TSK-nnn` with the scenario violated, steps, expected, actual, severity (blocker, major
  or minor) and evidence. It never sees a worker's submission or a review.
- The Leader records it as `DEF-nnn` and sets a fix task: the defect item (branch `task/DEF-nnn-<slug>`, a `scope`,
  `rounds: { review: n/3, defect: n/3 }`) holds the defect verbatim. Whether a defect is fixed in this release is
  settled against the requirement, in the Log.
- The worker gets the item, the defect verbatim and "defect round N/3". It is reviewed like any task, merged after a
  PASS, and retested at the next checkpoint. A retest that fails starts the next defect round; after the third the
  owner decides.
- A test that asserts the defective behaviour is changed by the fix, only that assertion, and the reviewer checks
  that nothing else in the file changes.

## Links
- Process and roles: `CLAUDE.md`, ADR-007; checks and budgets: ADR-008; the record folders: `records.md`.
