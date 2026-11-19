---
covers: [crates/cli/pack/traits/reservation.toml, crates/cli/pack/types/resource.toml, crates/cli/pack/types/reservation.toml, crates/cli/pack/views/reserved.toml, crates/cli/pack/views/stale.toml]
reviewed: 2026-11-18
---
# The ITIL pack: resources and reservations

Added in 0.3 (REQ-003 §2.3, §2.6; TSK-054). The pack's other traits and types: `README.md`; the workflows and
state categories: `workflows.md`.

## The reservation trait
`resource` (record reference), `holder` (user reference), `start`, `end` (datetime, after the start), all four
required, and `purpose` (text). Its exclusive window is on `resource`, from `start` to `end` (`[exclusive]` in the
trait file, `../fields-and-traits/exclusive-windows.md`): two open reservations of one resource cannot overlap.
- `end` after `start` refuses an empty or inverted window for its window (`end: must be after start`); the
  conflict check would count such a window as overlapping.
- `holder` is required: the reserve commands (TSK-055) fill it with me; `record create` must name it.
- A new database indexes `resource`, so the conflict check finds a resource's reservations through the index
  (`../../cli/packs/new-file.md`).

## The types
- `resource` RES: no trait; own field `kind` (text: database, environment, device …). Its name is the
  record's title and its description the base record's (`description` is a base field no trait may declare). Any
  record can be reserved, not only a resource (REQ-003 §4).
- `reservation` RSV: the reservation trait; open, done (released), cancelled.

## The view `reserved`
Open reservations holding their resource now or starting within 24 hours (`../../cli/find/status.md`). It names
the columns `resource`, `holder`, `start`, `end`, so `itil status` shows them in its text rows (TSK-058,
`../../cli/find/view-files.md`). A 0.2 database has no such view; one imported from a 0.3 export has it with
its columns.

## Resources in `stale` (a known trade-off)
An available resource is in category new, so the default view `stale` shows it once it has not been updated for
14 days, as it shows a reservation never released. Leaving resources out would change `stale` from 0.2, and a
0.2 database would then refuse the whole `pack import` of a 0.3 export on that view ("the key is in use with a
different content"). Importing the new types into existing databases matters more (Leader, 2026-11-18), so
`stale` stays as in 0.2. A query has no "not this type" test; a later fix needs one, or a change to `stale` that
existing databases take some other way.

## Databases made before 0.3
They are not changed when the binary gains these items. They get them through `itil pack import` of an export of
a new database (`../../cli/packs/README.md`): the unchanged views report `unchanged`, the new ones are added. The
index on `resource` is not part of a pack file: `itil index add resource` adds it.
