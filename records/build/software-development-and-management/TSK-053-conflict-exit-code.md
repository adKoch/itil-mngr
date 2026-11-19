---
id: TSK-053
title: "CLI: a conflict exits with code 3 and names the holder"
status: completed
requirement: REQ-003
release: 0.3
branch: task/TSK-053-conflict-exit-code
depends_on: [TSK-050]
scope: [crates/cli/src/failure.rs, crates/cli/src/failure/**, crates/cli/src/report.rs, crates/cli/tests/conflicts*.rs, wiki/pages/cli/README.md, wiki/pages/cli/errors/**, crates/storage/src/exclusive.rs, crates/storage/src/exclusive/**, crates/storage/tests/exclusive*.rs, wiki/pages/storage/persisting/exclusive-windows.md]
wiki:
  - wiki/pages/cli/README.md   # the command table and where exit codes are mentioned (the task's scope names it)
  - wiki/pages/cli/errors/records.md   # refusals of `record create|set|move`, which a conflict will now split off
  - wiki/pages/storage/persisting/records.md   # the storage error the conflict is told apart from
  - wiki/pages/testing/README.md   # binary tests run `itil` as a process on temporary databases
rounds: { review: 1/3, defect: 0/3 }
approved_by: owner (chat, 2026-11-18 — REQ-003 "Approved")
---
## Must read
[worker, reviewer]
- wiki/pages/cli/errors/README.md   # exit codes 0, 1 and 2 and how a refusal is printed in text and `--json`; this task adds code 3
- wiki/pages/cli/commands.md   # `Failure`: add a case only for a new exit code; `Report` and `context.print`

## Goal
Any command refused because of an exclusive-window conflict exits with code 3, different from a refusal (1) and a
usage error (2); stderr and `--json` name each conflicting record, its window and who holds it, so scripts and
agents can tell "taken" from "wrong input" (REQ-003 §2.1, owner answer 3).

## Acceptance criteria
```gherkin
Scenario: Taken
  Given RSV-5 holds DB-3 from 10:00 to 14:30 for alice
  When `itil record create` asks for DB-3 from 12:00 to 13:00
  Then exit code 3 and stderr says DB-3 is held by alice until 14:30 (RSV-5)

Scenario: For scripts
  When the same runs with `--json`
  Then exit code 3 and the JSON lists each conflicting record's key, holder, start and end

Scenario: Other refusals unchanged
  Then refusals that are not conflicts still exit with 1, and usage errors with 2
```

## Constraints
- The holder shown is the conflicting record's user field when the trait has one; otherwise its assignee, or none.
- Exit codes 0, 1, 2 keep their meaning (wiki cli/errors.md).

## Out of scope
- The reserve, release and extend commands (TSK-055).

## Testing notes
- Binary tests on a temporary database with a trait that has an exclusive rule (the pack's reservation type may
  not exist yet).

## Release notes
- A conflict exits with code 3 and names who holds the resource and until when.

## Log
- 2026-11-18 Leader: references set by the librarian @ 555ca9e.
- 2026-11-18 Leader: scope corrected after the librarian's flag (cli/errors.md moved to cli/errors/).
- 2026-11-18 Leader: dispatched to the worker (wave 3), branch from release/0.3 @ b363c8c.
- 2026-11-18 Leader: worker Exception (no code written): the storage refusal carries no holder, and only storage
  has the trait library and the record. Decision: option 1, the recommended one — scope adds storage's exclusive
  files, limited to a `holder` on `HeldWindow` (user field of the rule's trait, else assignee, else none), filled
  in the same transaction.
- 2026-11-18 Leader: worker submission @ c59231c (on a merge of release/0.3 @ 77007b0). Leader confirms the
  worker's addition of `on` (key values) to HeldWindow: the Taken scenario names the resource. Times print as
  stored (RFC 3339). Wiki lines (worker):
  Wiki: must-read wiki/pages/cli/errors/README.md — exit codes 0/1/2 and the `{"error", "problems"}` stderr JSON shape, which the conflict output extends with exit 3 and a `conflicts` list
  Wiki: must-read wiki/pages/cli/commands.md — "Add a Failure case only for a new exit code"; binary tests use `Sandbox::new().itil()` with `--db`
  Wiki: also used wiki/pages/storage/persisting/exclusive-windows.md, wiki/pages/metamodel/fields-and-traits/exclusive-windows.md, wiki/pages/cli/errors/records.md
  Wiki: updated wiki/pages/cli/errors/README.md (exit code 3; covers failure/**), wiki/pages/cli/errors/records.md (conflict lines and JSON), wiki/pages/storage/persisting/exclusive-windows.md (HeldWindow holder and on; tests/exclusive_holders.rs)
- 2026-11-18 Leader: sent to the reviewer (round 1).
- 2026-11-18 Leader: review round 1 — PASS (merge with release/0.3 @ 9b52480 passes all groups; exit 3 by hand for
  create, --json and move). Non-blocking: (1) non-text key values print as JSON in the text line; (2) commands.md
  "a Failure case only for a new exit code" → librarian; (3) a test does not assert its first reserve. Wiki lines:
  Wiki: must-read wiki/pages/cli/errors/README.md — exit codes 0/1/2 and the `{"error", "problems"}` stderr JSON; checked that the page now adds 3 for a conflict and that the `conflicts` list in records.md matches what the binary prints
  Wiki: must-read wiki/pages/cli/commands.md — "Add a `Failure` case only for a new exit code"; the conflict stays in `Refused` and only changes the exit code and output (suggestion 2)
  Wiki: read wiki/pages/development/reviewing.md, wiki/pages/development/reviewing-probes.md, wiki/pages/storage/persisting/exclusive-windows.md, wiki/pages/metamodel/itil-pack/reservations.md, wiki/pages/cli/errors/records.md
  Wiki: also used wiki/pages/cli/README.md (only points to errors/README.md for exit codes, still true)
- 2026-11-18 Leader: merged into release/0.3 (04c80e2); `scripts/check.sh` all groups pass.
