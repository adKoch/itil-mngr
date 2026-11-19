---
id: TSK-058
title: "itil status: the reserved view shows resource, holder and window as text"
status: completed
requirement: REQ-003
release: 0.3
branch: task/TSK-058-status-text-columns
depends_on: [TSK-054]
scope: [crates/kernel/src/views.rs, crates/kernel/src/views/**, crates/cli/src/commands/status/**, crates/cli/src/commands/records/output.rs, crates/cli/src/commands/views/file.rs, crates/cli/pack/views/reserved.toml, crates/storage/tests/views.rs, crates/cli/tests/pack_reservations.rs, crates/cli/tests/status*.rs, wiki/pages/cli/find/**, wiki/pages/storage/query/views.md, wiki/pages/metamodel/itil-pack/reservations.md]
wiki:
  - wiki/pages/metamodel/itil-pack/reservations.md   # the reservation fields (resource, holder, start, end) and the reserved view
  - wiki/pages/cli/find/views.md   # view commands and record list --view, which must print as before
  - wiki/pages/cli/commands.md   # context.now(), ITIL_NOW and how a command group and its binary tests are laid out
  - wiki/pages/testing/README.md   # binary tests on a temporary database
  - wiki/pages/storage/query/README.md   # the Query a view holds, if the text choice sits beside it
rounds: { review: 2/3, defect: 0/3 }
approved_by: owner (chat, 2026-11-18 — REQ-003 "Approved")
---
## Must read
[worker, reviewer]
- wiki/pages/cli/find/status.md   # closest model: the status text rows (`record_rows`), the default views and the reserved view
- wiki/pages/storage/query/views.md   # the stored View (serde, deny_unknown_fields): a new key must read old rows back
- wiki/pages/metamodel/development.md   # ADR-011: unknown keys and write/read symmetry for a changed stored shape
- wiki/pages/cli/find/view-files.md   # the view file form the pack views use, if a view names its columns there

## Goal
In the plain-text `itil status`, the "reserved" view shows each reservation's resource, holder, start and end, so a
reservation nobody released is visible at a glance, not only in `--json` (REQ-003 §2.6, owner answer 4).

## Acceptance criteria
```gherkin
Scenario: Reservations as text
  Given RSV-1 for RES-1 held by alice from 10:00 to 12:00 today, and it is 11:00
  When `itil status` runs
  Then the reserved view's row for RSV-1 shows RES-1, alice, and its start and end

Scenario: Other views unchanged
  Then every other default view prints its rows as in 0.2, and `--json` is unchanged
```

## Constraints
- A general way for a view to choose what its text rows show is preferred to a special case for reservations,
  if it stays within one worker session; otherwise raise an Exception with the options.
- A view stored before reads back and runs as before (ADR-011). Tests use temporary database files.

## Out of scope
- Changing the JSON of `status` or `record list`.

## Testing notes
- Binary tests on a new temporary database, with the time fixed by `ITIL_NOW` (TSK-052).

## Release notes
- `itil status` shows each reservation's resource, holder and window.

## Log
- 2026-11-18 Leader: created from the TSK-054 Exception (plain-text status rows are `key state title`, outside its
  scope). Needs a references batch before dispatch.
- 2026-11-18 Leader: references set by the librarian @ 3359b73; scope set from its list of code areas (kernel View,
  status rows, record rows, view files, the reserved view). Waits for TSK-052 (ITIL_NOW) to merge.
- 2026-11-18 Leader: dispatched to the worker (wave 4), branch from release/0.3 @ e2eb601.
- 2026-11-18 Leader: worker submission @ 1b4f94f (on release/0.3 @ e2eb601): views may name `columns` (general);
  the reserved view names resource, holder, start, end. Times print as stored, with nanoseconds when typed relative
  to now — for the RC. Views run on the clock, not ITIL_NOW. Wiki lines (worker):
  Wiki: must-read wiki/pages/cli/find/status.md — status text rows come from `records::record_rows` in records/output.rs, so status and record list cannot drift; I kept that by passing columns through the same function.
  Wiki: must-read wiki/pages/storage/query/views.md — `kernel::View` is serde with deny_unknown_fields and `add_stored` checks names only; the new key is serde-default/skip-if-empty and checked only in `Views::add`.
  Wiki: must-read wiki/pages/metamodel/development.md — ADR-011: a rule added later is checked on write (`add`), not on read (`add_stored`), so older databases still open.
  Wiki: must-read wiki/pages/cli/find/view-files.md — view files hold the stored view's keys; `columns` is documented there, including that in TOML it must come before `[query]`.
  Wiki: also used wiki/pages/cli/records/typed-times.md — ITIL_NOW moves only typed times; views run on `context.now()`.
  Wiki: updated wiki/pages/cli/find/status.md, wiki/pages/cli/find/view-files.md, wiki/pages/cli/find/views.md, wiki/pages/storage/query/views.md, wiki/pages/metamodel/itil-pack/reservations.md (new section "The view `reserved`")
- 2026-11-18 Leader: sent to the reviewer (round 1).
- 2026-11-18 Leader: review round 1 — CHANGES REQUESTED: (1, blocking) no limit on the number of columns (5000
  accepted). Non-blocking: (2) views.md says a view with a removed column field is refused (it prints `-`);
  (3) views follow the clock, not ITIL_NOW — kept for 0.3; (4) a loop rebuilds a set; (5) pack import prints the key
  twice → follow-up. Merge with release/0.3 @ e702232 passes. Sent back (round 2/3). Wiki lines (reviewer):
  Wiki: must-read wiki/pages/cli/find/status.md — status text rows come from `records::record_rows` so status and `record list` cannot drift; the change keeps a single function and passes `&[]` for record list.
  Wiki: must-read wiki/pages/storage/query/views.md — `kernel::View` is serde with deny_unknown_fields and `add_stored` checks names only; the new key is serde-default/skip-if-empty and checked only in `Views::add`.
  Wiki: must-read wiki/pages/metamodel/development.md — ADR-011: a rule checked on read is also checked on write; columns are checked on write only, which this permits.
  Wiki: must-read wiki/pages/cli/find/view-files.md — view files hold the stored view's keys, unknown keys refused; I confirmed that `columns` placed after `[query]` lands in the query and is refused, as the page now says.
  Wiki: read wiki/pages/development/reviewing.md (merge-tree and the detached-worktree merge check)
  Wiki: also used wiki/pages/storage/query/README.md (query parts are refused over their limits, the model for finding 1)
  Wiki: missing — no wiki rule line says every list in a stored definition must have a count limit; today only the reviewer checklist and bounds.rs say it.
- 2026-11-18 Leader: worker submission round 2 @ 141597d (on a merge of release/0.3 @ 3cc2ea9): at most 10 columns
  (`ViewError::TooManyColumns`). Wiki lines (worker):
  Wiki: updated wiki/pages/storage/query/views.md — the column limit and `TooManyColumns`; a column whose field was removed prints `-` and is not refused
  Wiki: updated wiki/pages/cli/find/view-files.md — at most 10 columns
- 2026-11-18 Leader: sent to the reviewer (round 2).
- 2026-11-18 Leader: review round 2 — PASS (5000-column probe refused; merge with release/0.3 @ fab1f6c passes all
  groups). Wiki lines (reviewer):
  Wiki: must-read wiki/pages/cli/find/status.md — status text rows come from `records::record_rows` so status and `record list` cannot drift; still one function, with `&[]` for record list.
  Wiki: must-read wiki/pages/storage/query/views.md — `add_stored` checks names only; the new column limit, like the column check, is applied in `Views::add` only.
  Wiki: must-read wiki/pages/metamodel/development.md — ADR-011: a rule checked on read must also be checked on write; the column limit is checked on write only, which this permits.
  Wiki: must-read wiki/pages/cli/find/view-files.md — view files hold the stored view's keys; the page now states "At most 10 columns", which matches what the binary does.
  Wiki: read wiki/pages/development/reviewing.md (the detached-worktree merge check)
  Wiki: also used wiki/pages/storage/query/README.md (the query limits the column limit follows)
- 2026-11-18 Leader: merged into release/0.3 (da363a8); `scripts/check.sh` all groups pass.
