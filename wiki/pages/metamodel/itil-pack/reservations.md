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
- `resource` RES: no trait; own field `kind` (text, required: database, environment, device …). Its name is the
  record's title and its description the base record's (`description` is a base field no trait may declare). Any
  record can be reserved, not only a resource (REQ-003 §4).
- `reservation` RSV: the reservation trait; open, done (released), cancelled.

## Resources stay out of `stale`
Resources are not work, so the default view `stale` leaves them out (Leader, 2026-11-18). A query has no "not this
type" test, so the view adds `{ on = { field = "kind" }, test = "empty" }`: `kind` is the resource's own field and
required, and field names are unique, so only resources have it. Listing every other type instead would drop
custom types from the view. A reservation never released still shows there after 14 days.

## Databases made before 0.3
They are not changed when the binary gains these items. They get them through `itil pack import` of an export of
a new database (`../../cli/packs/README.md`), with the `stale` view taken out of the file first: 0.3 changed it,
so the import refuses it ("the key is in use with a different content") and adds nothing. The index on `resource`
is not part of a pack file: `itil index add resource` adds it.
