---
covers: [crates/cli/pack/**]
reviewed: 2026-11-18
---
# The ITIL pack (built)

The base traits and types every new database starts with (REQ-001 §2.7); the content is the owner's list in the
v0.1 release plan ("M3 decisions", item 2). The files are `crates/cli/pack/traits/*.toml` and
`crates/cli/pack/types/*.toml`, in the form `itil trait add` and `itil type add` read; how they are loaded is in
`../../cli/packs/new-file.md`.

## Base traits
- `prioritization`: `impact`, `urgency`, `priority`, numbers from 1 to 4. Priority is set, not derived.
- `categorization`: `category`, `subcategory` (text).
- `service_context`: `service`, `configuration_item` (text).
- `planned_window`: `planned_start`, `planned_end` (datetime, after the start), `backout_plan` (markdown).
- `resolution`: `resolution_code` (text), `resolution_notes` (markdown), `resolved_at` (datetime, not stamped).
- `reservation` (0.3, REQ-003 §2.3): `resource` (record reference), `holder` (user reference), `start`, `end`
  (datetime, after the start), all four required, and `purpose` (text). Its exclusive window is on `resource`, from
  `start` to `end` (`[exclusive]` in the trait file, `../fields-and-traits/exclusive-windows.md`): two open
  reservations of one resource cannot overlap. `end` after `start` refuses an empty or inverted window for its
  window (`end: must be after start`) before any conflict check, which would count it as overlapping.
  `holder` is required: the reserve commands (TSK-055) fill it with me; `record create` must name it.

## Built-in traits
Who works on a record and when it is due are not a trait of the pack: a new database with the pack turns the
built-in traits assignment and due on, and scope stays off (`../builtin-traits/README.md`,
`../../cli/setup/builtin.md`). Until 0.2 the pack had an `assignment` trait (`assignee`, `assignment_group`) used by
every type; the built-in replaces
it, so no type lists it and field names stay unique (ADR-005; Leader, 2026-10-13). A 0.1 database keeps its trait
until assignment is turned on, which moves its values to the built-in ones (`../builtin-traits/README.md`).

## Default views
Ten views in `crates/cli/pack/views/` (REQ-002 §2.6; `reserved` from 0.3, REQ-003 §2.6); what each finds is in
`../../cli/find/status.md`.

## Types
Each entry: prefix; traits; own fields; workflow states in order.
- `incident` INC: prioritization, categorization, service_context, resolution; new, in_progress,
  on_hold, resolved, closed.
- `problem` PRB: the traits of incident; `known_error` (bool), `workaround` (markdown); new, assess, root_cause,
  fix_in_progress, resolved, closed.
- `change` CHG: prioritization, categorization, service_context, planned_window; `change_type` (enum:
  standard, normal, emergency); new, assess, authorize, scheduled, implement, review, closed.
- `service_request` REQ: prioritization, categorization, service_context; new, in_progress, fulfilled,
  closed.
- `release` REL: service_context, planned_window; `release_date` (datetime), `version` (text); planned,
  built, tested, deployed, closed.
- `task` TSK: prioritization; open, in_progress, done.
- `resource` RES (0.3): no trait; `kind` (text: database, environment, device …); available, retired. Its name is
  the record's title and its description the base record's (`description` is a base field no trait may declare).
- `reservation` RSV (0.3): reservation; open, done (released), cancelled.

Existing databases are not changed when the binary gains pack items: they get the 0.3 types, trait and view through
`itil pack import` of an export of a new database (`../../cli/packs/README.md`).

## Workflows and states
The moves between states, `required_on`, and the state categories: `workflows.md`.
