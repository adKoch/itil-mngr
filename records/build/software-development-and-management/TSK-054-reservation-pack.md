---
id: TSK-054
title: "Pack: resource and reservation types and the reserved view"
status: completed
requirement: REQ-003
release: 0.3
branch: task/TSK-054-reservation-pack
depends_on: [TSK-049]
scope: [crates/cli/pack/**, crates/cli/src/pack.rs, crates/cli/src/pack/**, crates/cli/tests/pack*.rs, crates/cli/tests/status_dashboard.rs, crates/cli/tests/db_init.rs, crates/cli/tests/status.rs, crates/cli/tests/status_support.rs, crates/cli/tests/views.rs, crates/cli/tests/views_relative.rs, crates/cli/tests/indexes.rs, crates/acceptance/tests/cli_pack_export_import.rs, crates/acceptance/tests/cli_v02_status.rs (pack counts only), wiki/pages/metamodel/itil-pack/**, wiki/pages/cli/find/status.md]
wiki:
  - wiki/pages/metamodel/itil-pack/workflows.md   # workflows, `cancelled` as last state and state categories for the reservation type
  - wiki/pages/cli/packs/README.md   # export and a second import must be unchanged
  - wiki/pages/cli/find/view-files.md   # view file keys and relative times for "open now or within 24 h"
  - wiki/pages/metamodel/types/type-example.md   # a type file with its categories
  - wiki/pages/cli/packs/import.md   # what an import of the new types into an existing database checks
rounds: { review: 2/3, defect: 0/3 }
approved_by: owner (chat, 2026-11-18 — REQ-003 "Approved")
---
## Must read
[worker, reviewer]
- wiki/pages/metamodel/itil-pack/README.md   # closest model: the pack's traits, types and default views; this task adds two types and a view
- wiki/pages/cli/packs/new-file.md   # how the compiled-in pack files are loaded into a new database
- wiki/pages/metamodel/writing-a-pack.md   # the trait, type and view file forms and what makes a load refuse them
- wiki/pages/cli/find/status.md   # the default views and the dashboard order; the new view "reserved"

## Goal
New databases get a `resource` type (RES: name, kind, description), a `reservation` type (RSV: resource, holder,
start, end — both required — and purpose) whose trait has an exclusive window on resource, and a default view
"reserved" on the dashboard listing reservations open now or starting within 24 h (REQ-003 §2.3, §2.6).

## Acceptance criteria
```gherkin
Scenario: The types
  Given a new database
  Then `itil type list` shows resource (RES) and reservation (RSV), and `itil trait show` the reservation rule

Scenario: Start and end required
  When a reservation is created without an end
  Then it is refused naming end

Scenario: Overlap refused
  Given RSV-1 for RES-1 from now to +2h
  When RSV-2 is created for RES-1 from +1h to +3h
  Then it is refused as a conflict naming RSV-1

Scenario: Reserved on the dashboard
  Given a reservation open now, one starting in 3 h, one ended an hour ago and one starting in 2 days
  Then `itil status` shows the view reserved with the first two, each with resource, holder, start and end

Scenario: Pack export
  Then `pack export` carries the two types, their traits and the view, and a second import is unchanged
```

## Constraints
- The reservation workflow has at least an open state and done and cancelled ones (release = done).
- Existing databases are not changed; they get the types through `pack import`.

## Out of scope
- The reserve, release and extend commands (TSK-055). Exit code 3 (TSK-053).

## Testing notes
- Binary tests on a new temporary database.

## Release notes
- New databases have resource and reservation types and a "reserved" view in `itil status`.

## Log
- 2026-11-18 Leader: references set by the librarian @ 555ca9e.
- 2026-11-18 Leader: scope corrected after the librarian's flag (metamodel/itil-pack/ is a folder).
- 2026-11-18 Leader (from the TSK-049 review): the pack's own trait reader (crates/cli/src/pack.rs) has no key for
  the exclusive rule yet — in this task's scope. The reservation's end must be after its start, so a bad window is
  refused for its window, not as a conflict (the kernel counts an empty or inverted window as overlapping).
- 2026-11-18 Leader: dispatched to the worker (wave 2), branch from release/0.3 @ f4a5bbb.
- 2026-11-18 Leader: told the worker (from TSK-050): new databases get an index on the reservation's `resource`.
- 2026-11-18 Leader: worker Exception @ f092179 (not submitted): 15 tests outside scope hard-code the 0.2 pack's
  counts (traits, types, views, no index). Decisions: (1) option 2, scope adds those test files incl. two acceptance
  files, pack counts only; (2) text `itil status` stays `key state title`, JSON carries resource/holder/start/end —
  text columns → new task TSK-058; (3) overlap untested here (TSK-050, milestone); (4) worker decisions accepted
  (holder required, open = category new, no index through pack import) except: `stale` leaves out resources;
  (5) bring up to date with release/0.3 and run all checks on the result. Wiki lines (worker):
  Wiki: must-read wiki/pages/metamodel/itil-pack/README.md — the pack's traits are base traits and its views live in crates/cli/pack/views/, so the new trait, types and view follow that layout
  Wiki: must-read wiki/pages/cli/packs/new-file.md — pack.rs keeps its own copy of the trait file form (`TraitFile`), so it had to learn the `exclusive` key itself
  Wiki: must-read wiki/pages/metamodel/writing-a-pack.md — `[traits.exclusive]` takes `on`, `start`, `end` on the trait's own datetime fields
  Wiki: must-read wiki/pages/cli/find/status.md — the dashboard shows the default views in pack order, each limited to 20, so reserved is appended last with limit 20
  Wiki: also used wiki/pages/metamodel/fields-and-traits/exclusive-windows.md, wiki/pages/metamodel/itil-pack/workflows.md, wiki/pages/cli/find/view-files.md, wiki/pages/metamodel/types/type-example.md
  Wiki: updated wiki/pages/metamodel/itil-pack/README.md, wiki/pages/metamodel/itil-pack/workflows.md, wiki/pages/cli/find/status.md, wiki/pages/cli/packs/new-file.md, wiki/pages/metamodel/README.md
- 2026-11-18 Leader: worker submission @ a5017f1 (read from the worker's file; hand-back refused). It reports that
  changing `stale` makes a 0.3 pack export refused whole by a 0.2 database ("view stale: key in use with a
  different content"). Decision: revert decision 4 — `stale` stays as in 0.2, `kind` optional again; resources in
  `stale` after 14 days is a known trade-off for the RC. Sent back to the worker before review.
- 2026-11-18 Leader: worker submission @ 328444a (read from the worker's file): stale reverted to 0.2, `kind`
  optional; all checks pass. Wiki lines as in the earlier entry, plus:
  Wiki: also used wiki/pages/storage/query/README.md
  Wiki: created wiki/pages/metamodel/itil-pack/reservations.md
- 2026-11-18 Leader: sent to the reviewer (round 1).
- 2026-11-18 Leader: review round 1 — PASS (merge clean, all groups pass; a real 0.2.0 database takes the 0.3 pack
  import, adding exactly the new trait, types and view). Non-blocking: (1) index_failure repeats indexes'
  failure_of → follow-up; (2) workflow tests assume `cancelled` last, resource's edge untested; (3) acceptance
  cli_v02_status.rs over 200 lines (old); (4) a record_reference accepts a key no record has → for TSK-055.
  Wiki lines (reviewer):
  Wiki: must-read wiki/pages/metamodel/itil-pack/README.md — the pack's traits are base traits and its default views come from crates/cli/pack/views/ in dashboard order; checked that the new trait, the two types and `reserved` (last) are listed there.
  Wiki: must-read wiki/pages/cli/packs/new-file.md — create_database adds the views in the draft file after the modes; checked the index on `resource` is added there too, so it appears with the file or not at all, and the page now says so.
  Wiki: must-read wiki/pages/metamodel/writing-a-pack.md — a pack trait takes an optional `[traits.exclusive]`; used it to check the export text (`[traits.exclusive]\non = ["resource"]`) and the round trip.
  Wiki: must-read wiki/pages/cli/find/status.md — until a dashboard is set, it shows every view in the order added; checked the 0.2 database with the imported pack shows `reserved`, and that the page's new `reserved` line matches the view file (end > now, start < now + 24h, soonest first).
  Wiki: read wiki/pages/development/reviewing.md, wiki/pages/metamodel/fields-and-traits/exclusive-windows.md, wiki/pages/cli/packs/import.md, wiki/pages/metamodel/itil-pack/workflows.md, wiki/pages/metamodel/itil-pack/reservations.md, wiki/pages/cli/setup/indexes.md, records/discover/business-analysis/REQ-003-resource-reservation.md
  Wiki: also used agents/reviewer/exclusive-window-probes.md, agents/reviewer/trait-rule-probes.md
  Wiki: missing — how to try a pack change against a database from the previous release (a 0.2.0 binary is in the nix store); written to /home/adam/projects/itil-mngr/agents/reviewer/pack-upgrade-probes.md for the librarian
- 2026-11-18 Leader: merge into release/0.3 (after TSK-050 and TSK-057) failed the test group:
  pack_reservations.rs builds two RES-1 windows from separate "now" readings that overlap by milliseconds, which
  TSK-050 now refuses. Merge undone (not pushed). Sent back to the worker (round 2/3) with the failure verbatim,
  plus the "Overlap refused" test now that TSK-050 is in.
- 2026-11-18 Leader: worker submission round 2 @ 133805e (on a merge of release/0.3 @ b363c8c; read from the
  worker's file): the ended reservation moved to RES-2; "Overlap refused" now tested; the trait-file workaround
  removed (TSK-057 in). Sent to the reviewer (round 2).
- 2026-11-18 Leader: review round 2 — PASS (merge with release/0.3 @ d2d7988 passes all groups; the reservation
  tests passed 15 of 15 runs; overlap refused by hand). Nitpick: a test does not check `trait add`'s exit status.
  Wiki lines (reviewer):
  Wiki: must-read wiki/pages/metamodel/itil-pack/README.md — the pack's traits load as base traits and its views come from crates/cli/pack/views/ in dashboard order; this round leaves the trait, types and view as they were in round 1.
  Wiki: must-read wiki/pages/cli/packs/new-file.md — tests/pack_files.rs adds each pack file with `trait add` / `type add` / `view add` so the form stays the same; checked that the page now says the rule is read by both copies of the trait file form, and that the copy-cut workaround is gone.
  Wiki: must-read wiki/pages/metamodel/writing-a-pack.md — `[traits.exclusive]` names the trait's own datetime fields; `trait add` of reservation.toml keeps the rule (checked through `trait show`).
  Wiki: must-read wiki/pages/cli/find/status.md — `reserved` shows windows with end after now and start before now + 24h; the fixed test still covers open now, in 3 h, ended and in 2 days.
  Wiki: read wiki/pages/metamodel/fields-and-traits/exclusive-windows.md (half-open windows: the touching 14:00 window was accepted)
  Wiki: missing — tests that build several windows from separate clock readings on one key can overlap by microseconds; added to /home/adam/projects/itil-mngr/agents/reviewer/pack-upgrade-probes.md for the librarian
- 2026-11-18 Leader: merged into release/0.3 (1e767b4); `scripts/check.sh` all groups pass.
