---
covers: [crates/kernel/src/relations.rs, crates/kernel/src/relations/**, crates/storage/src/links.rs]
reviewed: 2026-10-12
---
# Relations

A relation is a named, directed link between two records: `INC-1 caused_by CHG-3`.

- **Rule (REQ-001):** the kinds are a fixed set in the kernel (`RelationKind`): `caused_by`, `resolves`,
  `depends_on`, `affects`, `duplicates`, `relates_to`. Custom kinds are out of 0.1.
- A `Link` joins two record ids (ADR-010), never keys. The kernel refuses a link to the record itself and a link the
  source already has (`Link::add_to`), and the removal of a link that is not there (`Link::remove_from`).
- Each accepted change is a `LinkEvent` (`link_added`, `link_removed`) logged on the source record, in the same
  transaction as the change to the `links` table (`../storage/README.md`).
- Link events are not `RecordEvent`s: `events_of` does not return them; `link_events_of` does.
- Direction matters: `list` shows a record's outgoing links and the incoming links of other records.
