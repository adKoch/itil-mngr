---
id: TSK-050
title: "Storage: refuse a write whose window overlaps an open record"
status: completed
requirement: REQ-003
release: 0.3
branch: task/TSK-050-exclusive-windows-storage
depends_on: [TSK-049]
scope: [crates/storage/src/record_changes.rs, crates/storage/src/exclusive.rs, crates/storage/src/exclusive/**, crates/storage/src/error.rs, crates/storage/src/lib.rs, crates/storage/tests/exclusive*.rs, wiki/pages/storage/**]
wiki:
  - wiki/pages/storage/README.md   # the immediate write transaction and numbering, which the check shares
  - wiki/pages/storage/query/sql.md   # how storage reads a field path in SQL, for finding the conflicting records in one query
  - wiki/pages/storage/indexes.md   # an index on the key field keeps the conflict query from scanning the type
  - wiki/pages/storage/persisting/README.md   # the list of storage calls and their errors
  - wiki/pages/metamodel/types/type-example.md   # state categories: only new and active records count
rounds: { review: 2/3, defect: 0/3 }
approved_by: owner (chat, 2026-11-18 — REQ-003 "Approved")
---
## Must read
[worker, reviewer]
- wiki/pages/storage/persisting/records.md   # closest model: create, change and move records, several edits as one change in one transaction
- wiki/pages/storage/development.md   # checks on write, opening and writing from several processes, testing concurrency
- wiki/pages/testing/timing-and-load.md   # the two-connection case: loop a concurrency test before trusting it

## Goal
Creating a record, changing its key, start or end field, or moving it back to an open state is refused when its
window overlaps an open record with the same key under an exclusive-window rule; the refusal names every
conflicting record and its window (REQ-003 §2.1).

## Acceptance criteria
```gherkin
Scenario: An overlapping record is refused
  Given an open record for DB-3 from 10:00 to 12:00 under an exclusive rule
  When a record for DB-3 from 11:00 to 13:00 is created
  Then nothing is written, no event is logged, and the error names the first record and its window

Scenario: Moving the window or reopening is checked too
  Given two records for DB-3 that do not overlap, or a cancelled one that would
  When one's end is moved into the other's window, or the cancelled one is moved back to an open state
  Then the change is refused the same way

Scenario: Two writers at the same moment
  Given two connections to one database file
  When both create a record for DB-3 from 10:00 to 12:00 at the same time
  Then exactly one is written and the other is refused as a conflict

Scenario: Rules added later
  Given open records that already overlap when a type gains a trait with the rule
  Then they stay as stored, and only later changes to them are checked
```

## Constraints
- The check and the write are in the same write transaction (ADR-006); no overlap can be written by two processes.
- The error tells a conflict apart from other refusals, so the CLI can give it its own exit code.
- Finding the conflicting records stays one query, not a scan of all records of the type.
- `lib.rs`: only this task's own lines (ADR-012). Tests use temporary database files.

## Out of scope
- The CLI exit code and message (TSK-053). Re-checking stored records when a rule is added.

## Testing notes
- Storage tests on temporary files; the concurrency case with two connections to one file.

## Release notes
- The database refuses records whose exclusive window overlaps an open one.

## Log
- 2026-11-18 Leader: references set by the librarian @ 555ca9e.
- 2026-11-18 Leader: dispatched to the worker (wave 2), branch from release/0.3 @ f4a5bbb.
- 2026-11-18 Leader: worker submission @ fcd2c0b (on release/0.3 @ f4a5bbb); concurrency test looped 30/30.
  Decision on the index question: one query using an index on the key field when present meets the constraint; new
  databases get an index on the reservation's `resource` (TSK-054). Wiki lines (worker):
  Wiki: must-read wiki/pages/storage/persisting/records.md — a refused creation rolls back and takes no number; change_record checks the record the edits leave once, so the window check runs on that record before the update.
  Wiki: must-read wiki/pages/storage/development.md — concurrency tests are run in a loop before they are trusted (the two-connection test was looped 30 times).
  Wiki: must-read wiki/pages/testing/timing-and-load.md — `for i in $(seq 30); do cargo test -q -p storage --test <file> || break; done` used for exclusive_windows_concurrent.
  Wiki: also used wiki/pages/storage/indexes.md, wiki/pages/storage/query/sql.md (field_value_sql must be written into the SQL for an index to match; datetimes need itil_instant, so times are left to the kernel)
  Wiki: also used wiki/pages/metamodel/fields-and-traits/exclusive-windows.md (conflicts() skips the record itself by id, open means new or active)
  Wiki: created wiki/pages/storage/persisting/exclusive-windows.md
  Wiki: updated wiki/pages/storage/persisting/README.md, wiki/pages/storage/persisting/records.md, wiki/pages/storage/indexes.md
  Wiki: missing — metamodel/fields-and-traits/exclusive-windows.md still says "the caller (storage, TSK-050) chooses `others`"; this is still true, but a link to storage/persisting/exclusive-windows.md would help (outside this task's scope, not edited)
- 2026-11-18 Leader: sent to the reviewer (round 1).
- 2026-11-18 Leader: review round 1 — CHANGES REQUESTED: (1, blocking) merged with release/0.3 the new
  function-length lint fails on `Rules::check` and `create_record` (22 lines each). Non-blocking: (2) `is_open`
  repeated from the kernel → follow-up; (3) loose tuple and a test-only import; (4) persisting/README.md says
  "Storage never validates". All four ACs verified by hand; concurrency looped 30/30 on the merge. Sent back (round
  2/3). Wiki lines (reviewer):
  Wiki: must-read wiki/pages/storage/persisting/records.md — a refused creation rolls back and takes no number (checked by hand: RSV-2 after two refusals).
  Wiki: must-read wiki/pages/storage/development.md — concurrency tests are looped before they are trusted (looped exclusive_windows_concurrent 30 times on the merge result).
  Wiki: must-read wiki/pages/testing/timing-and-load.md — `for i in $(seq 30); do cargo test -q -p storage --test <file> || break; done` used as given.
  Wiki: read wiki/pages/development/reviewing.md (run the checks on the merge result in a detached worktree: that is how item 1 was found), wiki/guidelines.md, wiki/pages/storage/persisting/README.md, wiki/pages/storage/indexes.md
  Wiki: also used agents/reviewer/function-length-lint.md, agents/reviewer/trait-rule-probes.md (pack import to get a trait with an exclusive rule)
  Wiki: missing — the function-length limit and its lint are not described in the wiki as of f4a5bbb (only in .claude/rules/clean-code.md)
- 2026-11-18 Leader: worker submission round 2 @ 80d04ab (on a merge of release/0.3 @ fd0e5a6): check and
  create_record split under 20 lines, TraitRule a struct, persisting/README.md corrected. Wiki lines (worker):
  Wiki: must-read wiki/pages/storage/persisting/records.md — a refused creation rolls back and takes no number; the check runs on the record the kernel leaves, before any insert or update.
  Wiki: must-read wiki/pages/storage/development.md — concurrency tests are looped before they are trusted (exclusive_windows_concurrent: 30 runs in round 1; it passes again here).
  Wiki: must-read wiki/pages/testing/timing-and-load.md — the `for i in $(seq 30)` loop for the two-connection test.
  Wiki: also used wiki/pages/development/rust.md — check_function_length.py counts from the `fn` line to its closing brace, with a limit of 20 lines.
  Wiki: updated wiki/pages/storage/persisting/README.md
- 2026-11-18 Leader: sent to the reviewer (round 2).
- 2026-11-18 Leader: review round 2 — PASS (merge with release/0.3 @ 1c5432c passes all groups; concurrency 30/30).
  Wiki lines (reviewer):
  Wiki: must-read wiki/pages/storage/persisting/records.md — a refused creation rolls back and takes no number: `numbered` still runs inside the same write transaction, before the check.
  Wiki: must-read wiki/pages/storage/development.md — concurrency tests are looped before they are trusted: looped the two-connection test 30 times on the merge result.
  Wiki: must-read wiki/pages/testing/timing-and-load.md — `for i in $(seq 30); do cargo test -q -p storage --test <file> || break; done` used as given.
  Wiki: read wiki/pages/development/reviewing.md (check the merge result in a detached worktree), wiki/pages/storage/persisting/README.md
  Wiki: also used agents/reviewer/function-length-lint.md
- 2026-11-18 Leader: merged into release/0.3 (01c29c6); `scripts/check.sh` all groups pass.
